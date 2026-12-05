use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
};
use al_ui::{
    common::{Align, Globals},
    text::common::{Charset, FontSpec, ShapeOptions},
    ui::{
        event::UiEvent,
        layout::{Justify, LayoutKind, LayoutParams},
        renderer::UiRenderer,
        tree::NodeId,
        widget::WidgetAction,
        widgets::{Button, Slider},
    },
};

pub const BUFFER_CAPACITY: usize = 4096;

pub struct UiState {
    renderer: UiRenderer,
    window_size: Vec2,
    last_cursor: Vec2,
    last_mods: winit::keyboard::ModifiersState,
    play_button_id: NodeId,
    slider_id: NodeId,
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
            play_button_id: NodeId::default(),
            slider_id: NodeId::default(),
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

        let play_label = state
            .renderer()
            .shape("Play", font, ShapeOptions::new(0.08))
            .unwrap();
        let play_btn = Button::new(play_label, [0.02, 0.02], [0.3, 0.6, 0.3, 1.], false);
        let play_id = state.renderer_mut().tree_mut().create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(play_btn),
        );
        state.play_button_id = play_id;

        let slider_label = state
            .renderer()
            .shape("Slider", font, ShapeOptions::new(0.05))
            .unwrap();
        let value_label = state
            .renderer()
            .shape("0.50", font, ShapeOptions::new(0.05))
            .unwrap();
        let slider = Slider::new(slider_label, value_label, 0.5, 0., 1.);
        let slider_id = state.renderer_mut().tree_mut().create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(slider),
        );
        state.slider_id = slider_id;

        state
            .renderer
            .set_globals(&Globals::new(Vec2::from(state.window_size.y), 2.));

        let root_id = state.renderer().tree().root_id();
        let tree = state.renderer_mut().tree_mut();
        tree.set_layout_params(
            tree.root_id(),
            LayoutParams::default()
                .with_padding(Vec4::from(0.05))
                .with_gap(0.05)
                .with_align_cross(Align::Center)
                .with_justify_main(Justify::Center),
        );
        tree.add_child(root_id, play_id);
        tree.add_child(root_id, slider_id);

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
                WidgetAction::ButtonClicked => {
                    if id == self.play_button_id {
                        eprintln!("Button Pressed");
                    }
                }
                WidgetAction::SliderChanged(v) => {
                    if id == self.slider_id {
                        eprintln!("Slider value changed to {v}")
                    }
                }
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

    pub fn resize(&mut self, window_size: Vec2) {
        self.window_size = window_size;
        //TODO: If using pixel instead of NDC
        //self.renderer_mut().set_viewport(Aabb2d::new(Vec2::ZERO, window_size));
    }

    pub fn render(&mut self, view: &wgpu::TextureView, encoder: &mut wgpu::CommandEncoder) {
        self.renderer_mut().render(view, encoder)
    }
}
