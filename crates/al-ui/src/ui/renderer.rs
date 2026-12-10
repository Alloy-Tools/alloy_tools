use crate::{
    common::{Globals, UiError},
    quad::QuadRenderer,
    sdf::SdfRenderer,
    text::{
        atlas_generator::AtlasGenConfig,
        atlas_state::AtlasState,
        common::{
            AtlasHandle, FontError, FontHandle, FontSpec, ShapeOptions, ShapedText, TextStyle,
        },
        TextRenderer,
    },
    ui::{
        event::UiEvent,
        tree::{NodeId, UiTree},
        widget::WidgetAction,
    },
};
use al_math::{
    aabb::Aabb2d,
    sdf::Sdf2dPrim,
    vec::{Vec2, Vec4},
};
use std::sync::Arc;

#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq)]
pub struct DirtyCheck {
    layout_dirty: bool,
    paint_dirty: bool,
}

impl DirtyCheck {
    pub fn new() -> Self {
        Self {
            layout_dirty: false,
            paint_dirty: false,
        }
    }

    pub fn mark_layout_dirty(&mut self) {
        self.layout_dirty = true;
        self.paint_dirty = true;
    }

    pub fn mark_paint_dirty(&mut self) {
        self.paint_dirty = true;
    }

    pub fn layout_dirty(&self) -> bool {
        self.layout_dirty
    }

    pub fn paint_dirty(&self) -> bool {
        self.paint_dirty
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UiCommand {
    Quad {
        aabb: Aabb2d,
        color: Vec4,
        clip: Option<Aabb2d>,
    },
    Sdf {
        prim: Sdf2dPrim,
        clip: Option<Aabb2d>,
    },
    Text {
        shaped: Arc<ShapedText>,
        position: Vec2,
        style: TextStyle,
        clip: Option<Aabb2d>,
    },
}

pub fn clip_of(command: &UiCommand) -> Option<Aabb2d> {
    match command {
        UiCommand::Quad { clip, .. } => *clip,
        UiCommand::Sdf { clip, .. } => *clip,
        UiCommand::Text { clip, .. } => *clip,
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct QuadInstance {
    min: Vec2,
    max: Vec2,
    color: Vec4,
}

impl QuadInstance {
    pub fn from_rect(aabb: Aabb2d, color: Vec4) -> Self {
        Self {
            min: aabb.min,
            max: aabb.max,
            color,
        }
    }
}

pub struct UiBatcher {
    quads: Vec<QuadInstance>,
    quad_renderer: QuadRenderer,
    sdfs: Vec<Sdf2dPrim>,
    sdf_renderer: SdfRenderer,
    text: TextRenderer,
    atlases: AtlasState,
    globals: wgpu::Buffer,
}

impl UiBatcher {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        quad_buffer_capacity: usize,
        sdf_buffer_capacity: usize,
        text_buffer_capacity: usize,
    ) -> Self {
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("UI Globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            quads: Vec::new(),
            quad_renderer: QuadRenderer::new(device, format, quad_buffer_capacity, &globals),
            sdfs: Vec::new(),
            sdf_renderer: SdfRenderer::new(device, format, sdf_buffer_capacity, &globals),
            text: TextRenderer::new(device, format, text_buffer_capacity, globals.clone()),
            atlases: AtlasState::new(device.clone(), queue.clone()),
            globals,
        }
    }

    fn clear(&mut self) {
        self.quads.clear();
        self.sdfs.clear();
        self.text.batcher_mut().clear();
    }

    pub fn atlases(&self) -> &AtlasState {
        &self.atlases
    }

    pub fn atlases_mut(&mut self) -> &mut AtlasState {
        &mut self.atlases
    }

    pub fn build_atlas(
        &mut self,
        config: AtlasGenConfig,
        specs: Vec<FontSpec>,
    ) -> Result<(AtlasHandle, Vec<FontHandle>), FontError> {
        self.atlases.build_atlas(
            config,
            specs,
            self.text.quads_buffer(),
            self.text.effects_buffer(),
            &self.globals,
            self.text.bind_group_layout(),
        )
    }

    pub fn text_renderer(&self) -> &TextRenderer {
        &self.text
    }

    pub fn text_renderer_mut(&mut self) -> &mut TextRenderer {
        &mut self.text
    }

    pub fn render(
        &mut self,
        commands: &[UiCommand],
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        if commands.is_empty() {
            return;
        }
        self.clear();

        let mut run_start = 0;
        for i in 1..=commands.len() {
            let boundary =
                i == commands.len() || clip_of(&commands[i]) != clip_of(&commands[run_start]);
            if !boundary {
                continue;
            }
            self.draw_run(&commands[run_start..i], queue, view, encoder);
            run_start = i;
        }
    }

    fn draw_run(
        &mut self,
        run: &[UiCommand],
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        let clip = clip_of(&run[0]);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("UI Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        if let Some(c) = clip {
            let size = c.size();
            pass.set_scissor_rect(
                c.min.x.max(0.0) as u32,
                c.min.y.max(0.0) as u32,
                size.x.max(0.0) as u32,
                size.y.max(0.0) as u32,
            );
        }

        // Bucket into three sub-batches. NOTE: within a clip run, all quads
        // draw first, then all sdfs, then all text.
        let batcher = self.text.batcher_mut();
        self.quads.clear();
        self.sdfs.clear();
        batcher.clear();
        for cmd in run {
            match cmd {
                UiCommand::Quad { aabb, color, .. } => {
                    self.quads.push(QuadInstance::from_rect(*aabb, *color));
                }
                UiCommand::Sdf { prim, .. } => {
                    self.sdfs.push(*prim);
                }
                UiCommand::Text {
                    shaped,
                    position,
                    style,
                    ..
                } => {
                    batcher.queue(shaped, [position.x, position.y], style);
                }
            }
        }

        self.quad_renderer.render(&mut pass, queue, &self.quads);
        self.sdf_renderer.render(&mut pass, queue, &self.sdfs);
        self.text.render(queue, &self.atlases, &mut pass);
    }
}

pub struct UiRenderer {
    queue: wgpu::Queue,
    viewport: Aabb2d,
    tree: UiTree,
    pending_events: Vec<UiEvent>,
    commands: Vec<UiCommand>,
    batcher: UiBatcher,
}

impl UiRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        viewport: Aabb2d,
        format: wgpu::TextureFormat,
        quad_buffer_capacity: usize,
        sdf_buffer_capacity: usize,
        text_buffer_capacity: usize,
    ) -> Self {
        Self {
            queue: queue.clone(),
            tree: UiTree::new(viewport),
            viewport,
            pending_events: Vec::new(),
            commands: Vec::new(),
            batcher: UiBatcher::new(
                device,
                queue,
                format,
                quad_buffer_capacity,
                sdf_buffer_capacity,
                text_buffer_capacity,
            ),
        }
    }

    pub fn tree(&self) -> &UiTree {
        &self.tree
    }

    pub fn tree_mut(&mut self) -> &mut UiTree {
        &mut self.tree
    }

    pub fn batcher(&self) -> &UiBatcher {
        &self.batcher
    }

    pub fn batcher_mut(&mut self) -> &mut UiBatcher {
        &mut self.batcher
    }

    pub fn build_atlas(
        &mut self,
        config: AtlasGenConfig,
        specs: Vec<FontSpec>,
    ) -> Result<(AtlasHandle, Vec<FontHandle>), FontError> {
        self.batcher.build_atlas(config, specs)
    }

    pub fn shape(
        &self,
        text: &str,
        font: FontHandle,
        options: ShapeOptions,
    ) -> Result<ShapedText, FontError> {
        self.batcher.atlases.shape(text, font, options)
    }

    pub fn take_actions(&mut self) -> Vec<(NodeId, WidgetAction)> {
        self.tree.take_actions()
    }

    pub fn set_globals(&self, globals: &Globals) {
        self.queue
            .write_buffer(&self.batcher.globals, 0, bytemuck::bytes_of(globals));
    }

    pub fn render(
        &mut self,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), UiError> {
        for ev in self.pending_events.drain(..) {
            self.tree.route_event(ev)?;
        }

        self.tree.run_layout(self.viewport)?;
        self.tree.propagate_clip(None)?;
        self.tree.run_paint(&self.batcher.atlases)?;
        self.tree.collect_commands(&mut self.commands)?;

        self.batcher
            .render(&mut self.commands, &self.queue, view, encoder);
        Ok(())
    }

    pub fn viewport(&self) -> Aabb2d {
        self.viewport
    }

    pub fn set_viewport(&mut self, viewport: Aabb2d) -> Result<(), UiError> {
        self.viewport = viewport;
        self.tree.mark_layout_dirty(self.tree.root_id())
    }

    pub fn push_event(&mut self, ev: UiEvent) {
        self.pending_events.push(ev);
    }
}
