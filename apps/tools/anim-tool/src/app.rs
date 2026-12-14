use crate::{
    block_on, designer_state::DesignerState, render::RenderState, showcase_state::ShowcaseState,
    ui_state::UiState,
};
use al_math::aabb::Aabb2d;
use al_ui::{
    text::common::{
        AtlasHandle, FontHandle, OutlineSpec, ShapeOptions, TextInstance, TextStyle, WaveSpec,
        WrapMode,
    },
    ui::action::ActionRegistry,
};
use std::sync::Arc;
use winit::{application::ApplicationHandler, event::WindowEvent, window::Window};

const TITLE: &str = "Skeleton2D Designer Tool";
const START_SIZE: winit::dpi::LogicalSize<i32> = winit::dpi::LogicalSize::new(800, 600);
pub const SCRUB_TOL: f32 = 1. / 30.;
pub const FIXED_FPS: f32 = 60.;
pub const FIXED_DT: f32 = 1. / FIXED_FPS;
pub const CAM_KEY_SPEED: f32 = 0.5;

pub enum State {
    Designer(DesignerState),
    Showcase(ShowcaseState),
    Text,
    Ui(UiState, ActionRegistry<UiState>),
}

pub struct App {
    window: Option<Arc<Window>>,
    render_state: Option<RenderState>,
    state: State,
    // Text-mode input state.
    text_camera_keys: crate::common_state::CameraKeys,
    text_cursor_px: [f32; 2],
    text_scroll: f32,
    text_zoom: f32,
}

impl App {
    pub fn new() -> Self {
        Self {
            window: None,
            render_state: None,
            state: State::Text,
            text_camera_keys: crate::common_state::CameraKeys::default(),
            text_cursor_px: [0.0, 0.0],
            text_scroll: 0.0,
            text_zoom: 1.0,
        }
    }

    pub fn run(&mut self) -> Result<(), winit::error::EventLoopError> {
        winit::event_loop::EventLoop::new().unwrap().run_app(self)
    }

    pub fn update(&mut self) {
        match &mut self.state {
            State::Designer(state) => state.update(),
            State::Showcase(state) => state.update(),
            State::Text => {}
            State::Ui(state, action_handlers) => {
                if let Some(rs) = &mut self.render_state {
                    rs.atlas_timeline.tick();
                    let actions = state.renderer_mut().take_actions();
                    action_handlers.dispatch(state, actions);
                    state.update(rs.atlas_timeline.time())
                }
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        // Create window once
        if self.window.is_none() {
            let window = Arc::new(
                event_loop
                    .create_window(
                        Window::default_attributes()
                            .with_title(TITLE)
                            .with_inner_size(START_SIZE),
                    )
                    .expect("Failed to create window"),
            );
            self.window = Some(window.clone());
            // Init wgpu using new window
            self.render_state = Some(block_on(RenderState::new(window)));
        }
    }

    fn about_to_wait(&mut self, _: &winit::event_loop::ActiveEventLoop) {
        self.update();
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match &event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == winit::event::ElementState::Released
                    && let winit::keyboard::PhysicalKey::Code(code) = event.physical_key =>
            {
                use winit::keyboard::KeyCode;
                match code {
                    KeyCode::Escape => {
                        event_loop.exit();
                        return;
                    }
                    KeyCode::F1 => {
                        match self.state {
                            State::Designer(_) => {
                                self.state = State::Showcase(ShowcaseState::new())
                            }
                            State::Showcase(_) => self.state = State::Text,
                            State::Text => {
                                if let Some(rs) = &self.render_state {
                                    let size = self
                                        .window
                                        .as_ref()
                                        .map(|w| {
                                            let size = w.inner_size();
                                            [size.width as f32, size.height as f32]
                                        })
                                        .expect("Event comes from window");

                                    let (state, registry) = UiState::new(
                                        &rs.device,
                                        &rs.queue,
                                        Aabb2d::new([0., 0.], size),
                                        rs.config.format,
                                        size,
                                    );

                                    self.state = State::Ui(state, registry);
                                }
                            }
                            State::Ui(_, _) => {
                                self.state = State::Designer(DesignerState::default())
                            }
                        }
                        return;
                    }
                    _ => {}
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == winit::event::ElementState::Released
                    && let winit::keyboard::PhysicalKey::Code(code) = event.physical_key =>
            {
                use winit::keyboard::KeyCode;
                if matches!(self.state, State::Text) {
                    match code {
                        KeyCode::KeyW => self.text_camera_keys.cam_up = false,
                        KeyCode::KeyS => self.text_camera_keys.cam_down = false,
                        KeyCode::KeyD => self.text_camera_keys.cam_right = false,
                        KeyCode::KeyA => self.text_camera_keys.cam_left = false,
                        _ => {}
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if matches!(self.state, State::Text) {
                    let scroll = match delta {
                        winit::event::MouseScrollDelta::LineDelta(_, y) => *y,
                        winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                    };
                    self.text_scroll = scroll;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if matches!(self.state, State::Text) {
                    self.text_cursor_px = [position.x as f32, position.y as f32];
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == winit::event::ElementState::Pressed
                    && let winit::keyboard::PhysicalKey::Code(code) = event.physical_key =>
            {
                use winit::keyboard::KeyCode;
                if matches!(self.state, State::Text) {
                    match code {
                        KeyCode::KeyW => self.text_camera_keys.cam_up = true,
                        KeyCode::KeyS => self.text_camera_keys.cam_down = true,
                        KeyCode::KeyD => self.text_camera_keys.cam_right = true,
                        KeyCode::KeyA => self.text_camera_keys.cam_left = true,
                        KeyCode::Equal => self.text_zoom *= 1.2,
                        KeyCode::Minus => self.text_zoom /= 1.2,
                        _ => {}
                    }
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(render_state) = &mut self.render_state {
                    render_state.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => match &mut self.state {
                State::Designer(designer_state) => {
                    if let Some(render_state) = &mut self.render_state {
                        render_state.render_designer(designer_state);
                    }
                }
                State::Showcase(showcase_state) => {
                    if let Some(render_state) = &mut self.render_state {
                        render_state.render_showcase(showcase_state.to_render([
                            render_state.config.width as f32,
                            render_state.config.height as f32,
                        ]));
                    }
                }
                State::Text => {
                    if let Some(render_state) = &mut self.render_state {
                        render_state.render_text(
                            &[
                                TextInstance::new(
                                    "Hello MTSDF",
                                    [40., 250.],
                                    FontHandle::new(AtlasHandle::new(0), 0),
                                    ShapeOptions::new(40.).with_wrap(WrapMode::PerWord),
                                    TextStyle::new()
                                        .with_fill(Some([1., 1., 1., 1.]))
                                        .with_gradient(Some([0., 0.1, 0.5, 1.]))
                                        .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 3.))),
                                ),
                                TextInstance::new(
                                    "Hello MTSDF",
                                    [40., 450.],
                                    FontHandle::new(AtlasHandle::new(0), 0),
                                    ShapeOptions::new(40.).with_wrap(WrapMode::PerWord),
                                    TextStyle::new()
                                        .with_fill(Some([1., 1., 1., 1.]))
                                        .with_gradient(Some([0., 0.1, 0.5, 1.]))
                                        .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 5.)))
                                        .with_bold(Some(1.)),
                                ),
                                TextInstance::new(
                                    "Hello MTSDF",
                                    [40., 650.],
                                    FontHandle::new(AtlasHandle::new(0), 0),
                                    ShapeOptions::new(40.).with_wrap(WrapMode::PerWord),
                                    TextStyle::new()
                                        .with_fill(Some([1., 1., 1., 1.]))
                                        .with_gradient(Some([0., 0.1, 0.5, 1.]))
                                        .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 3.)))
                                        .with_italics(Some(-0.2)),
                                ),
                                TextInstance::new(
                                    "Text char wrapping test",
                                    [600., 250.],
                                    FontHandle::new(AtlasHandle::new(0), 0),
                                    ShapeOptions::new(60.).with_max_width(Some(400.)),
                                    TextStyle::new()
                                        .with_fill(Some([1., 0.5, 0.5, 1.]))
                                        .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 3.)))
                                        .with_glyph_wave(Some(WaveSpec::new(3., 100., 5.)))
                                        .with_underline_color(Some([0., 0., 0., 1.]))
                                        .with_underline_thickness(Some(5.)),
                                ),
                                TextInstance::new(
                                    "Text word wrapping test",
                                    [600., 550.],
                                    FontHandle::new(AtlasHandle::new(0), 0),
                                    ShapeOptions::new(60.)
                                        .with_max_width(Some(400.))
                                        .with_wrap(WrapMode::PerWord),
                                    TextStyle::new()
                                        .with_fill(Some([1., 0.5, 0.5, 1.]))
                                        .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 3.)))
                                        .with_style_wave(Some(WaveSpec::new(3., 100., 5.)))
                                        .with_strikethrough_color(Some([0., 0., 0., 1.]))
                                        .with_strikethrough_thickness(Some(5.)),
                                ),
                            ],
                            self.text_cursor_px,
                            self.text_zoom,
                        );
                    }
                }
                State::Ui(state, _) => {
                    if let Some(rs) = &self.render_state {
                        let surface_texture = match rs.surface.get_current_texture() {
                            wgpu::CurrentSurfaceTexture::Success(t)
                            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                            _ => return,
                        };
                        let view = surface_texture.texture.create_view(&Default::default());
                        let mut encoder = rs.device.create_command_encoder(&Default::default());
                        //TODO: Pass actual `dt`
                        state.render(&view, &mut encoder, 0.01).unwrap();
                        rs.queue.submit(Some(encoder.finish()));
                        rs.queue.present(surface_texture);
                    }
                }
            },
            /*WindowEvent::Focused(focused) => {
                if let Some(window) = &self.window {
                    window.set_cursor_visible(!focused);
                }
            }*/
            _ => {}
        }
        match &mut self.state {
            State::Designer(state) => state.window_event(event),
            State::Showcase(state) => state.window_event(event),
            State::Text => {}
            State::Ui(state, _) => state.window_event(event),
        }
    }
}
