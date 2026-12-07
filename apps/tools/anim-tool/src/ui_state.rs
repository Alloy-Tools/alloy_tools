use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
};
use al_ui::{
    common::{Align, Globals},
    text::common::{Charset, FontHandle, FontSpec, ShapeOptions},
    ui::{
        event::UiEvent,
        layout::{Justify, LayoutKind, LayoutParams},
        renderer::UiRenderer,
        tree::NodeId,
        widget::WidgetAction,
        widgets::{Button, Slider, TextInput, Tooltip},
    },
};

pub const BUFFER_CAPACITY: usize = 4096;

pub struct UiState {
    renderer: UiRenderer,
    window_size: Vec2,
    last_cursor: Vec2,
    last_mods: winit::keyboard::ModifiersState,
    font: FontHandle,
    play_button_id: NodeId,
    slider_id: NodeId,
    text_id: NodeId,
    //scroll_id: NodeId,
    tooltip_id: NodeId,
}

impl UiState {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        viewport: Aabb2d,
        format: wgpu::TextureFormat,
        window_size: impl Into<Vec2>,
    ) -> Self {
        let mut state = Self {
            renderer: UiRenderer::new(
                device,
                queue,
                viewport,
                format,
                BUFFER_CAPACITY,
                BUFFER_CAPACITY,
                BUFFER_CAPACITY,
            ),
            window_size: window_size.into(),
            last_cursor: Vec2::ZERO,
            last_mods: winit::keyboard::ModifiersState::empty(),
            font: FontHandle::default(),
            play_button_id: NodeId::default(),
            slider_id: NodeId::default(),
            text_id: NodeId::default(),
            //scroll_id: NodeId::default(),
            tooltip_id: NodeId::default(),
        };
        let font = state
            .renderer_mut()
            .build_atlas(
                Default::default(),
                vec![FontSpec::new(
                    "Asul",
                    "apps/tools/anim-tool/src/font_files/asul/Asul-Regular.ttf",
                    Charset::Ascii,
                )],
            )
            .expect("Atlas should build")
            .1[0];
        state.font = font;

        // Button
        {
            let play_label = state
                .renderer()
                .shape("Play", font, ShapeOptions::new(30.))
                .unwrap();
            let play_btn = Button::new(play_label, [12., 8.], [0.3, 0.6, 0.3, 1.], false);
            state.play_button_id = state.renderer_mut().tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(play_btn),
            );
        }

        // Slider
        {
            let shape_ops = ShapeOptions::new(20.);
            let slider_label = state.renderer().shape("Slider", font, shape_ops).unwrap();
            let value_label = state.renderer().shape("0.50", font, shape_ops).unwrap();
            let slider = Slider::new(slider_label, value_label, font, shape_ops, 0.5, 0., 1., 2);
            state.slider_id = state.renderer_mut().tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(slider),
            );
        }

        // Text input
        {
            let shape_ops = ShapeOptions::new(20.);
            let text_input = TextInput::new(
                state
                    .renderer()
                    .shape("Type Here", font, shape_ops)
                    .unwrap(),
                font,
                shape_ops,
            );
            state.text_id = state.renderer_mut().tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(text_input),
            );
        }

        // Scroll
        {
            //let scroll = Scroll::new([0., 0.], None);
        }

        // Tooltip
        {
            let tooltip = Tooltip::new(
                state
                    .renderer
                    .shape("This is a tooltip example.", font, ShapeOptions::new(24.))
                    .unwrap(),
            );
            state.tooltip_id = state.renderer_mut().tree_mut().create_node(
                LayoutKind::Absolute,
                LayoutParams::default(),
                Some(tooltip),
            );
        }

        let root_id = state.renderer().tree().root_id();
        let tree = state.renderer.tree_mut();
        tree.set_layout_params(
            tree.root_id(),
            LayoutParams::default()
                .with_padding(Vec4::from(8.))
                .with_gap(8.)
                .with_align_cross(Align::Center)
                .with_justify_main(Justify::Center),
        )
        .unwrap();
        tree.add_child(root_id, state.play_button_id).unwrap();
        tree.add_child(root_id, state.slider_id).unwrap();
        tree.add_child(root_id, state.text_id).unwrap();
        tree.add_child(root_id, state.tooltip_id).unwrap();

        // Set globals once at start
        state.renderer.set_globals(&Globals::new(state.window_size));
        state
    }

    pub fn renderer(&self) -> &UiRenderer {
        &self.renderer
    }

    pub fn renderer_mut(&mut self) -> &mut UiRenderer {
        &mut self.renderer
    }

    pub fn update(&mut self) {
        for (id, action) in self.renderer_mut().take_actions() {
            match action {
                WidgetAction::Clicked => {
                    if id == self.play_button_id {
                        eprintln!("Button Pressed");
                    }
                }
                WidgetAction::FloatChanged(v) => {
                    if id == self.slider_id {
                        eprintln!("Slider value changed to {v}");
                    }
                }
                WidgetAction::BoolChanged(v) => eprintln!("Bool changed to {v}"),
                WidgetAction::IntChanged(v) => eprintln!("Int changed to {v}"),
                _ => {}
            }
        }
    }

    pub fn window_event(&mut self, event: winit::event::WindowEvent) {
        if let Some(ev) = UiEvent::from_window_event(
            &event,
            self.window_size,
            self.renderer.viewport(),
            &mut self.last_cursor,
            &mut self.last_mods,
        ) {
            self.renderer_mut().push_event(ev);
        }
    }

    #[allow(unused)]
    pub fn resize(&mut self, window_size: Vec2) {
        self.window_size = window_size;
        self.renderer_mut()
            .set_viewport(Aabb2d::new(Vec2::ZERO, window_size));
        self.renderer_mut().set_globals(&Globals::new(window_size));
    }

    pub fn render(
        &mut self,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), al_ui::common::UiError> {
        if let Some(hovered) = self.renderer.tree().hovered() {
            if hovered == self.play_button_id {
                //TODO: have tooltip set own aabb
                let size = self
                    .renderer()
                    .tree()
                    .node(self.tooltip_id)
                    .and_then(|n| n.widget().map(|w| w.preferred_size(n, Vec2::ZERO)))
                    .unwrap_or(Vec2::new(120.0, 24.0));
                let pos = self.last_cursor + Vec2::new(15.0, 15.0);
                let aabb = Aabb2d::new(pos, pos + size);
                self.renderer
                    .tree_mut()
                    .set_node_aabb(self.tooltip_id, aabb)?;
                self.renderer
                    .tree_mut()
                    .with_widget(self.tooltip_id, |t: &mut Tooltip| t.show())?;
            } else {
                self.renderer
                    .tree_mut()
                    .with_widget(self.tooltip_id, |t: &mut Tooltip| t.hide())?;
            }
        } else {
            self.renderer
                .tree_mut()
                .with_widget(self.tooltip_id, |t: &mut Tooltip| t.hide())?;
        }
        self.renderer_mut().render(view, encoder)
    }
}
