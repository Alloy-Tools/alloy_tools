use std::collections::HashMap;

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
        widgets::{Button, Checkbox, Label, ProgressBar, Slider, TextInput},
    },
};

pub const BUFFER_CAPACITY: usize = 4096;

pub struct UiState {
    renderer: UiRenderer,
    window_size: Vec2,
    last_cursor: Vec2,
    last_mods: winit::keyboard::ModifiersState,
    font: FontHandle,
    ids: HashMap<String, NodeId>,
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
            ids: HashMap::new(),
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
        let root_id = state.renderer().tree().root_id();

        let button_shape = state
            .renderer
            .shape("Play", font, ShapeOptions::new(30.))
            .unwrap();
        state.ids.insert(
            "Button".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(Button::new(
                    button_shape,
                    [12., 8.],
                    [0.3, 0.6, 0.3, 1.],
                    false,
                )),
            ),
        );

        let slider_shape_ops = ShapeOptions::new(20.);
        let slider_shape = state
            .renderer()
            .shape("Slider", font, slider_shape_ops)
            .unwrap();
        let slider_value_shape = state
            .renderer()
            .shape("0.50", font, slider_shape_ops)
            .unwrap();
        state.ids.insert(
            "Slider".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(Slider::new(
                    slider_shape,
                    slider_value_shape,
                    font,
                    slider_shape_ops,
                    0.5,
                    0.,
                    1.,
                    2,
                )),
            ),
        );

        let text_shape_ops = ShapeOptions::new(20.);
        let text_shape = state
            .renderer
            .shape("Type Here", font, text_shape_ops)
            .unwrap();
        state.ids.insert(
            "Text".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),//.with_clip_to_self(true),
                Some(TextInput::new(text_shape, font, text_shape_ops, 120.)),
            ),
        );

        let tooltip_shape = state
            .renderer
            .shape("This is a tooltip example.", font, ShapeOptions::new(24.))
            .unwrap();
        let tooltip_id = state.renderer_mut().tree_mut().create_node(
            LayoutKind::Absolute,
            LayoutParams::default(),
            Some(al_ui::ui::widgets::Tooltip::new(tooltip_shape)),
        );
        state.ids.insert("Tooltip".into(), tooltip_id);

        let label_shape = state
            .renderer
            .shape("Label", font, ShapeOptions::new(30.))
            .unwrap();
        state.ids.insert(
            "Label".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(Label::new(label_shape, Vec4::ONE)),
            ),
        );

        let checkbox_shape = state
            .renderer
            .shape("Checkbox", font, ShapeOptions::new(30.))
            .unwrap();
        state.ids.insert(
            "Checkbox".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(Checkbox::new(
                    checkbox_shape,
                    20.,
                    10.,
                    Vec4::ONE,
                    Vec4::ONE,
                    [0., 0., 0., 1.],
                    false,
                    false,
                )),
            ),
        );
        state.ids.insert(
            "Progress".into(),
            state.renderer.tree_mut().create_node(
                LayoutKind::Row,
                LayoutParams::default(),
                Some(ProgressBar::new(120., 0., Vec4::ONE, [1., 0., 0., 1.], 20.)),
            ),
        );

        let tree = state.renderer.tree_mut();
        tree.add_child(root_id, *state.ids.get("Button").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Slider").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Text").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Tooltip").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Label").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Checkbox").unwrap())
            .unwrap();
        tree.add_child(root_id, *state.ids.get("Progress").unwrap())
            .unwrap();

        tree.set_layout_params(
            tree.root_id(),
            LayoutParams::default()
                .with_padding(Vec4::from(8.))
                .with_gap(40.)
                .with_align_cross(Align::Center)
                .with_justify_main(Justify::Center),
        )
        .unwrap();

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

    pub fn update(&mut self, time: f32) {
        let time_01 = (time * 0.5).rem_euclid(1.);
        self.renderer
            .tree_mut()
            .with_widget(*self.ids.get("Progress").unwrap(), |p: &mut ProgressBar| {
                p.set_value(time_01)
            })
            .unwrap();
        for (id, action) in self.renderer_mut().take_actions() {
            match action {
                WidgetAction::Clicked => {
                    if id == *self.ids.get("Button").unwrap() {
                        eprintln!("Button Pressed");
                    }
                }
                WidgetAction::FloatChanged(v) => {
                    if id == *self.ids.get("Slider").unwrap() {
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
            if hovered == *self.ids.get("Button").unwrap() {
                //TODO: have tooltip set own aabb with just cursor pos input
                let size = self
                    .renderer()
                    .tree()
                    .node(*self.ids.get("Tooltip").unwrap())
                    .and_then(|n| n.widget().map(|w| w.preferred_size(n, Vec2::ZERO)))
                    .unwrap_or(Vec2::new(120., 24.));
                let pos = self.last_cursor + Vec2::new(15.0, 15.0);
                let aabb = Aabb2d::new(pos, pos + size);
                self.renderer
                    .tree_mut()
                    .set_node_aabb(*self.ids.get("Tooltip").unwrap(), aabb)?;
                self.renderer.tree_mut().with_widget(
                    *self.ids.get("Tooltip").unwrap(),
                    |t: &mut al_ui::ui::widgets::Tooltip| t.show(),
                )?;
            } else {
                self.renderer.tree_mut().with_widget(
                    *self.ids.get("Tooltip").unwrap(),
                    |t: &mut al_ui::ui::widgets::Tooltip| t.hide(),
                )?;
            }
        } else {
            self.renderer.tree_mut().with_widget(
                *self.ids.get("Tooltip").unwrap(),
                |t: &mut al_ui::ui::widgets::Tooltip| t.hide(),
            )?;
        }
        self.renderer_mut().render(view, encoder)
    }
}
