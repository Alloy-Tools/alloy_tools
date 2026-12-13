use std::{collections::HashMap, sync::Arc};

use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
};
use al_ui::{
    common::{Align, Globals, UiError},
    text::common::{Charset, FontHandle, FontSpec, ShapeOptions},
    ui::{
        event::UiEvent,
        layout::{Justify, LayoutKind, LayoutParams},
        renderer::UiRenderer,
        tree::NodeId,
        widget::WidgetAction,
        widgets::{Button, Checkbox, Label, ProgressBar, Slider, TextInput, Tooltip},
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

        let label_shape = Arc::new(
            state
                .renderer
                .shape("Label", font, ShapeOptions::new(30.))
                .unwrap(),
        );
        let text_shape_ops = ShapeOptions::new(20.);
        let text_shape = state
            .renderer
            .shape("Type Here", font, text_shape_ops)
            .unwrap();
        let text_tooltip = Arc::new(
            state
                .renderer
                .shape("This is a text input field", font, ShapeOptions::new(20.))
                .unwrap(),
        );
        let checkbox_shape = state
            .renderer
            .shape("Checkbox", font, ShapeOptions::new(30.))
            .unwrap();
        let check_tooltip = Arc::new(
            state
                .renderer
                .shape("This is a checkbox", font, ShapeOptions::new(20.))
                .unwrap(),
        );
        let slider_shape_ops = ShapeOptions::new(20.);
        let slider_label = state
            .renderer()
            .shape("Slider", font, slider_shape_ops)
            .unwrap();
        let slider_value_label = state
            .renderer()
            .shape("0.50", font, slider_shape_ops)
            .unwrap();
        let button_label = state
            .renderer
            .shape("Play", font, ShapeOptions::new(30.))
            .unwrap();
        let button_tooltip = Arc::new(
            state
                .renderer
                .shape("This is a button", font, ShapeOptions::new(20.))
                .unwrap(),
        );

        let tree = state.renderer.tree_mut();
        let tip_id = tree.create_node(
            LayoutKind::Absolute,
            LayoutParams::default(),
            Some(Tooltip::new(label_shape.clone())),
            None,
        );
        tree.add_child(root_id, tip_id).unwrap();
        tree.set_system_tooltip(tip_id).unwrap();
        let content_id = tree.create_node(
            LayoutKind::Column,
            LayoutParams::default().with_gap(20.).with_padding(8.),
            Some(al_ui::ui::widgets::Content),
            None,
        );
        let label_id = tree.create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(Label::new(label_shape, Vec4::ONE)),
            None,
        );
        let text_id = tree.create_node(
            LayoutKind::Row,
            LayoutParams::default().with_clip_to_self(true),
            Some(TextInput::new(text_shape, font, text_shape_ops, 120.)),
            Some(text_tooltip),
        );
        let checkbox_id = tree.create_node(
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
            Some(check_tooltip),
        );
        let progress_bar_id = tree.create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(ProgressBar::new(120., 0., Vec4::ONE, [1., 0., 0., 1.], 20.)),
            None,
        );
        let slider_id = tree.create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(Slider::new(
                slider_label,
                slider_value_label,
                font,
                slider_shape_ops,
                0.5,
                0.,
                1.,
                2,
            )),
            None,
        );
        let play_button_id = tree.create_node(
            LayoutKind::Row,
            LayoutParams::default(),
            Some(Button::new(
                button_label,
                [12., 8.],
                [0.3, 0.6, 0.3, 1.],
                false,
            )),
            Some(button_tooltip),
        );

        state.ids.insert("Content".into(), content_id);
        state.ids.insert("Label".into(), label_id);
        state.ids.insert("Text".into(), text_id);
        state.ids.insert("Checkbox".into(), checkbox_id);
        state.ids.insert("Progress".into(), progress_bar_id);
        state.ids.insert("Slider".into(), slider_id);
        state.ids.insert("Button".into(), play_button_id);

        tree.add_child(content_id, label_id).unwrap();
        tree.add_child(content_id, text_id).unwrap();
        tree.add_child(content_id, checkbox_id).unwrap();
        tree.add_child(content_id, progress_bar_id).unwrap();
        tree.add_child(content_id, slider_id).unwrap();
        tree.add_child(content_id, play_button_id).unwrap();

        // Scroll wraps content
        let scroll_id = tree.create_node(
            LayoutKind::Column,
            LayoutParams::default().with_grow(1.),
            Some(al_ui::ui::widgets::Scroll::new([0., 0.], None)),
            None,
        );
        state.ids.insert("Scroll".into(), scroll_id);
        tree.add_child(scroll_id, content_id).unwrap();

        let sidebar_id = tree.create_node(
            LayoutKind::Column,
            LayoutParams::default()
                .with_padding(8.)
                .with_gap(8.)
                .with_grow(1.)
                .with_clip_to_self(true),
            Some(al_ui::ui::widgets::Panel::new([0.05, 0.05, 0.08, 1.])),
            None,
        );
        state.ids.insert("Sidebar".into(), sidebar_id);
        tree.add_child(sidebar_id, scroll_id).unwrap();

        let main_id = tree.create_node(
            LayoutKind::Column,
            LayoutParams::default()
                .with_padding(8.)
                .with_gap(8.)
                .with_grow(3.),
            Some(al_ui::ui::widgets::Panel::new([0.08, 0.08, 0.1, 1.])),
            None,
        );

        tree.add_child(root_id, sidebar_id).unwrap();
        tree.add_child(root_id, main_id).unwrap();

        tree.set_layout_params(
            tree.root_id(),
            LayoutParams::default()
                .with_padding(8.)
                .with_gap(8.)
                .with_align_cross(Align::Stretch)
                .with_justify_main(Justify::Start),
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
                WidgetAction::FloatChanged(v) if id == *self.ids.get("Slider").unwrap() => {
                    eprintln!("Slider value changed to {v}")
                }
                WidgetAction::BoolChanged(v) => eprintln!("Bool changed to {v}"),
                WidgetAction::IntChanged(v) => eprintln!("Int changed to {v}"),
                WidgetAction::TextChanged if Some(&id) == self.ids.get("Text") => {
                    eprintln!(
                        "Text changed to: {}",
                        self.renderer
                            .tree()
                            .as_widget(id, |text: &TextInput| text.text().to_string())
                            .unwrap()
                    )
                }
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
    pub fn resize(&mut self, window_size: Vec2) -> Result<(), UiError> {
        self.window_size = window_size;
        self.renderer_mut()
            .set_viewport(Aabb2d::new(Vec2::ZERO, window_size))?;
        self.renderer_mut().set_globals(&Globals::new(window_size));
        Ok(())
    }

    pub fn render(
        &mut self,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
        dt: f32,
    ) -> Result<(), UiError> {
        self.renderer_mut().render(view, encoder, dt)
    }
}
