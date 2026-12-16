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
        action::WidgetAction,
        event::UiEvent,
        tree::{NodeId, UiTree},
    },
};
use al_math::{
    aabb::Aabb2d,
    sdf::Sdf2dPrim,
    vec::{Vec2, Vec4},
};
use std::{ops::Range, sync::Arc};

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

impl UiCommand {
    /// Push a rect: pure quad if no rounding, SDF otherwise.
    pub fn rect(aabb: Aabb2d, color: Vec4, radii: Vec4, clip: Option<Aabb2d>) -> Self {
        if radii == Vec4::ZERO {
            Self::Quad { aabb, color, clip }
        } else {
            Self::Sdf {
                prim: Sdf2dPrim::rounded_rect(
                    aabb.center(),
                    aabb.size() * 0.5,
                    radii,
                    [1., 0., 0., 1.],
                    color,
                    Vec4::ZERO,
                ),
                clip,
            }
        }
    }
}

pub fn clip_of(command: &UiCommand) -> Option<Aabb2d> {
    match command {
        UiCommand::Quad { clip, .. } => *clip,
        UiCommand::Sdf { clip, .. } => *clip,
        UiCommand::Text { clip, .. } => *clip,
    }
}

#[repr(C)]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, bytemuck::Pod, bytemuck::Zeroable,
)]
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

//TODO: Remove after `anim-tool` refactor
#[deprecated = "Use UiLogic + TextRenderer + IconBatcher"]
pub struct UiBatcher {
    quads: Vec<QuadInstance>,
    quad_runs: Vec<Range<u32>>,
    sdfs: Vec<Sdf2dPrim>,
    sdf_runs: Vec<Range<u32>>,
    text: Vec<(Arc<ShapedText>, Vec2, TextStyle)>,
    text_runs: Vec<Range<u32>>,
    quad_renderer: QuadRenderer,
    sdf_renderer: SdfRenderer,
    text_renderer: TextRenderer,
    atlases: AtlasState,
    globals: wgpu::Buffer,
    view_size: Vec2,
    runs: Vec<(Option<Aabb2d>, Range<usize>)>,
}

#[allow(deprecated)]
impl UiBatcher {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        view_size: Vec2,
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
            quad_runs: Vec::new(),
            sdfs: Vec::new(),
            sdf_runs: Vec::new(),
            text: Vec::new(),
            text_runs: Vec::new(),
            quad_renderer: QuadRenderer::new(device, format, quad_buffer_capacity, &globals),
            sdf_renderer: SdfRenderer::new(device, format, sdf_buffer_capacity, &globals),
            text_renderer: TextRenderer::new(device, format, text_buffer_capacity, globals.clone()),
            atlases: AtlasState::new(device.clone(), queue.clone()),
            globals,
            view_size,
            runs: Vec::new(),
        }
    }

    fn clear(&mut self) {
        self.quads.clear();
        self.quad_runs.clear();
        self.sdfs.clear();
        self.sdf_runs.clear();
        self.text.clear();
        self.text_runs.clear();
        self.runs.clear();
        self.text_renderer.batcher_mut().clear();
    }

    pub fn set_view_size(&mut self, view_size: impl Into<Vec2>) {
        self.view_size = view_size.into();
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
            self.text_renderer.quads_buffer(),
            self.text_renderer.effects_buffer(),
            &self.globals,
            self.text_renderer.bind_group_layout(),
        )
    }

    pub fn text_renderer(&self) -> &TextRenderer {
        &self.text_renderer
    }

    pub fn text_renderer_mut(&mut self) -> &mut TextRenderer {
        &mut self.text_renderer
    }

    //TODO: since layers arent used, use `&[UiCommand]` with `.map(|(_, cmd)| cmd)` instead of `&[(i32, UiCommand)]`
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

        let mut start = 0;
        for i in 1..=commands.len() {
            let a = commands.get(i).map(clip_of);
            let b = commands.get(start).map(clip_of);
            if i == commands.len() || a != b {
                self.runs.push((clip_of(&commands[start]), start..i));
                start = i;
            }
        }

        let mut text_quad_count = 0;
        for (_, range) in &self.runs {
            let q0 = self.quads.len() as u32;
            let s0 = self.sdfs.len() as u32;
            let t0 = text_quad_count;
            for cmd in &commands[range.clone()] {
                match cmd {
                    UiCommand::Quad { aabb, color, .. } => {
                        self.quads.push(QuadInstance::from_rect(*aabb, *color))
                    }
                    UiCommand::Sdf { prim, .. } => self.sdfs.push(*prim),
                    UiCommand::Text {
                        shaped,
                        position,
                        style,
                        ..
                    } => {
                        self.text.push((Arc::clone(shaped), *position, *style));
                        text_quad_count += shaped.quads().len() as u32;
                    }
                }
            }
            self.quad_runs.push(q0..self.quads.len() as u32);
            self.sdf_runs.push(s0..self.sdfs.len() as u32);
            self.text_runs.push(t0..text_quad_count);
        }

        self.quad_renderer.prepare(queue, &self.quads);
        self.sdf_renderer.prepare(queue, &self.sdfs);
        self.text_renderer.prepare(queue, &self.text).ok();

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

        let w = self.view_size.x.max(1.) as u32;
        let h = self.view_size.y.max(1.) as u32;
        for (i, (clip, _)) in self.runs.iter().enumerate() {
            if let Some(c) = clip {
                let size = c.size();
                pass.set_scissor_rect(
                    c.min.x.max(0.) as u32,
                    c.min.y.max(0.) as u32,
                    size.x.max(0.) as u32,
                    size.y.max(0.) as u32,
                );
            } else {
                pass.set_scissor_rect(0, 0, w, h);
            }
            self.quad_renderer
                .draw_range(&mut pass, self.quad_runs[i].clone());
            self.sdf_renderer
                .draw_range(&mut pass, self.sdf_runs[i].clone());
            self.text_renderer
                .draw_range(&mut pass, &self.atlases, self.text_runs[i].clone())
                .ok();
        }
    }
}

//TODO: Remove after `anim-tool` refactor
#[deprecated = "Use UiLogic + TextRenderer + IconBatcher"]
pub struct UiRenderer {
    queue: wgpu::Queue,
    viewport: Aabb2d,
    tree: UiTree,
    pending_events: Vec<UiEvent>,
    commands: Vec<(i32, UiCommand)>,
    #[allow(deprecated)]
    batcher: UiBatcher,
}

#[allow(deprecated)]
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
                viewport.size(),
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

    pub fn create_node(
        &mut self,
        kind: super::layout::LayoutKind,
        params: super::layout::LayoutParams,
        widget: Option<impl Into<Box<dyn super::widget::WidgetBox>>>,
        tooltip_label: Option<Arc<ShapedText>>,
    ) -> NodeId {
        self.tree
            .create_node(kind, params, widget, tooltip_label, &self.batcher.atlases)
    }

    pub fn add_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), UiError> {
        self.tree.add_child(parent, child)
    }

    pub fn remove_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), UiError> {
        self.tree.remove_child(parent, child)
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
        dt: f32,
    ) -> Result<(), UiError> {
        for ev in self.pending_events.drain(..) {
            self.tree.route_event(ev)?;
        }
        self.tree.update_tooltips(dt)?;
        self.tree.run_layout(self.viewport)?;
        self.tree.propagate_clip(None)?;
        self.tree.run_paint(&self.batcher.atlases)?;
        self.tree.collect_commands(&mut self.commands)?;
        self.batcher.render(
            &self
                .commands
                .iter()
                .map(|(_, c)| c.clone())
                .collect::<Vec<_>>(),
            &self.queue,
            view,
            encoder,
        );
        Ok(())
    }

    pub fn viewport(&self) -> Aabb2d {
        self.viewport
    }

    pub fn set_viewport(&mut self, viewport: Aabb2d) -> Result<(), UiError> {
        self.viewport = viewport;
        self.batcher.set_view_size(viewport.size());
        self.tree.mark_layout_dirty(self.tree.root_id())
    }

    pub fn push_event(&mut self, ev: UiEvent) {
        self.pending_events.push(ev);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IconBatcher {
    quads: Vec<QuadInstance>,
    quad_runs: Vec<Range<u32>>,
    sdfs: Vec<Sdf2dPrim>,
    sdf_runs: Vec<Range<u32>>,
    quad_renderer: QuadRenderer,
    sdf_renderer: SdfRenderer,
    runs: Vec<(Option<Aabb2d>, Range<usize>)>,
}

impl IconBatcher {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        quad_capacity: usize,
        sdf_capacity: usize,
        globals: &wgpu::Buffer,
    ) -> Self {
        Self {
            quads: Vec::new(),
            quad_runs: Vec::new(),
            sdfs: Vec::new(),
            sdf_runs: Vec::new(),
            quad_renderer: QuadRenderer::new(device, format, quad_capacity, globals),
            sdf_renderer: SdfRenderer::new(device, format, sdf_capacity, globals),
            runs: Vec::new(),
        }
    }

    pub fn render(
        &mut self,
        commands: &[(i32, UiCommand)],
        text_renderer: &mut TextRenderer,
        atlases: &AtlasState,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
        view_size: Vec2,
        scale_factor: f32,
    ) -> Result<(), UiError> {
        if commands.is_empty() {
            return Ok(());
        }
        self.clear();

        let mut start = 0;
        for i in 1..=commands.len() {
            let a = commands.get(i).map(|(l, c)| (*l, clip_of(c)));
            let b = commands.get(start).map(|(l, c)| (*l, clip_of(c)));
            if i == commands.len() || a != b {
                self.runs.push((clip_of(&commands[start].1), start..i));
                start = i;
            }
        }

        let mut text_quads = Vec::new();
        let mut text_quad_count = 0;
        let mut text_runs = Vec::new();
        for (_, range) in &self.runs {
            let q0 = self.quads.len() as u32;
            let s0 = self.sdfs.len() as u32;
            let t0 = text_quad_count;
            for (_, cmd) in &commands[range.clone()] {
                match cmd {
                    UiCommand::Quad { aabb, color, .. } => {
                        self.quads.push(QuadInstance::from_rect(*aabb, *color));
                    }
                    UiCommand::Sdf { prim, .. } => self.sdfs.push(*prim),
                    UiCommand::Text {
                        shaped,
                        position,
                        style,
                        ..
                    } => {
                        text_quads.push((Arc::clone(shaped), *position, *style));
                        text_quad_count += shaped.quads().len() as u32;
                    }
                }
            }
            self.quad_runs.push(q0..self.quads.len() as u32);
            self.sdf_runs.push(s0..self.sdfs.len() as u32);
            text_runs.push(t0..text_quad_count);
        }

        self.quad_renderer.prepare(queue, &self.quads);
        self.sdf_renderer.prepare(queue, &self.sdfs);
        text_renderer.prepare(queue, &text_quads)?;

        // Single pass, scissor + draws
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
        let phys_w = (view_size.x.max(1.) * scale_factor) as u32;
        let phys_h = (view_size.y.max(1.) * scale_factor) as u32;
        for (i, (clip, _)) in self.runs.iter().enumerate() {
            if let Some(c) = clip {
                let size = c.size();
                pass.set_scissor_rect(
                    (c.min.x.max(0.) * scale_factor) as u32,
                    (c.min.y.max(0.) * scale_factor) as u32,
                    (size.x.max(0.) * scale_factor) as u32,
                    (size.y.max(0.) * scale_factor) as u32,
                );
            } else {
                pass.set_scissor_rect(0, 0, phys_w, phys_h);
            }
            self.quad_renderer
                .draw_range(&mut pass, self.quad_runs[i].clone());
            self.sdf_renderer
                .draw_range(&mut pass, self.sdf_runs[i].clone());
            text_renderer.draw_range(&mut pass, atlases, text_runs[i].clone())?;
        }
        Ok(())
    }

    fn clear(&mut self) {
        self.quads.clear();
        self.quad_runs.clear();
        self.sdfs.clear();
        self.sdf_runs.clear();
        self.runs.clear();
    }
}
