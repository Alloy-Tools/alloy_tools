use crate::app::{
    commands::{Commands, WindowCommand},
    config::{ControlFlow, GpuConfig, LoopConfig, WindowConfig, WindowMode},
    context::{GpuContext, RenderFrame},
    input::InputEvent,
};
use al_math::vec::Vec2;
use std::{fmt::Debug, sync::Arc, time::Instant};
use winit::{
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::ModifiersState,
    window::Window,
};

#[derive(Debug)]
pub enum AppError {
    EventLoop(winit::error::EventLoopError),
    Os(winit::error::OsError),
    Surface(wgpu::CreateSurfaceError),
    Adapter(wgpu::RequestAdapterError),
    Device(wgpu::RequestDeviceError),
    AlreadyRun,
    Fatal(String),
    Recoverable(String),
}

impl AppError {
    pub fn is_fatal(&self) -> bool {
        if matches!(self, AppError::Recoverable(_)) {
            false
        } else {
            true
        }
    }
}

impl From<winit::error::EventLoopError> for AppError {
    fn from(e: winit::error::EventLoopError) -> Self {
        Self::EventLoop(e)
    }
}
impl From<winit::error::OsError> for AppError {
    fn from(e: winit::error::OsError) -> Self {
        Self::Os(e)
    }
}
impl From<wgpu::CreateSurfaceError> for AppError {
    fn from(e: wgpu::CreateSurfaceError) -> Self {
        Self::Surface(e)
    }
}
impl From<wgpu::RequestAdapterError> for AppError {
    fn from(e: wgpu::RequestAdapterError) -> Self {
        Self::Adapter(e)
    }
}
impl From<wgpu::RequestDeviceError> for AppError {
    fn from(e: wgpu::RequestDeviceError) -> Self {
        Self::Device(e)
    }
}
impl From<String> for AppError {
    fn from(s: String) -> Self {
        Self::Fatal(s)
    }
}
impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}
impl std::error::Error for AppError {}

pub trait AppLogic: Debug + 'static {
    type RenderData;
    type AppCmd: Clone + PartialEq + Eq + std::hash::Hash + 'static;

    fn init(&mut self, _gpu: &GpuContext) -> Result<(), AppError> {
        Ok(())
    }
    fn update(&mut self, _dt: f32, _cmds: &mut Commands<Self::AppCmd>) -> Result<(), AppError> {
        Ok(())
    }
    fn fixed_update(
        &mut self,
        _dt: f32,
        _cmds: &mut Commands<Self::AppCmd>,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn handle_input(
        &mut self,
        _ev: &InputEvent,
        _cmds: &mut Commands<Self::AppCmd>,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn render_data(&self) -> &Self::RenderData;
    fn on_error(&mut self, _err: &AppError) {}
    fn on_exit(&mut self) {}
}

pub trait AppRenderer: Debug + 'static {
    type RenderData;
    fn init(gpu: &GpuContext, data: &Self::RenderData) -> Result<Self, AppError>
    where
        Self: Sized;
    fn resize(&mut self, _size: PhysicalSize<u32>, _scale: f64) -> Result<(), AppError> {
        Ok(())
    }
    fn render(&mut self, frame: RenderFrame<'_>, data: &Self::RenderData) -> Result<(), AppError>;
}

pub struct App<D: 'static, AppCmd: Clone + PartialEq + Eq + std::hash::Hash + 'static> {
    logic: Option<Box<dyn AppLogic<RenderData = D, AppCmd = AppCmd>>>,
    renderer_factory: Option<
        Box<dyn FnOnce(&GpuContext, &D) -> Result<Box<dyn AppRenderer<RenderData = D>>, AppError>>,
    >,
    window_config: WindowConfig,
    gpu_config: GpuConfig,
    config: LoopConfig,
    event_loop: Option<EventLoop<()>>,
    state: Option<RunningState<D, AppCmd>>,
}

impl<D: 'static, C: Clone + PartialEq + Eq + std::hash::Hash + 'static> App<D, C> {
    pub(crate) fn new(
        logic: Box<dyn AppLogic<RenderData = D, AppCmd = C>>,
        renderer_factory: Box<
            dyn FnOnce(&GpuContext, &D) -> Result<Box<dyn AppRenderer<RenderData = D>>, AppError>,
        >,
        window_config: WindowConfig,
        gpu_config: GpuConfig,
        config: LoopConfig,
        event_loop: EventLoop<()>,
    ) -> Self {
        Self {
            logic: Some(logic),
            renderer_factory: Some(renderer_factory),
            window_config,
            gpu_config,
            config,
            event_loop: Some(event_loop),
            state: None,
        }
    }

    pub fn run(mut self) -> Result<(), AppError> {
        let event_loop = self.event_loop.take().ok_or(AppError::AlreadyRun)?;
        event_loop.run_app(&mut self)?;
        Ok(())
    }

    fn try_init(&mut self, event_loop: &ActiveEventLoop) -> Result<(), AppError> {
        // Window
        let attributes = Window::default_attributes()
            .with_title(self.window_config.title.clone())
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.window_config.size.0 as f64,
                self.window_config.size.1 as f64,
            ))
            .with_decorations(self.window_config.decorations)
            .with_resizable(self.window_config.resizable)
            .with_transparent(self.window_config.transparent);

        let attributes = match self.window_config.min_size {
            Some((w, h)) => {
                attributes.with_min_inner_size(winit::dpi::LogicalSize::new(w as f64, h as f64))
            }
            None => attributes,
        };
        let window = Arc::new(event_loop.create_window(attributes)?);

        // Instance + surface
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone())?;

        // Adapter
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            power_preference: self.gpu_config.power_preference,
            ..Default::default()
        }))?;

        // Device + queue
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("app device"),
                ..Default::default()
            }))?;

        // Format
        let format = self.gpu_config.format.unwrap_or_else(|| {
            let caps = surface.get_capabilities(&adapter);
            caps.formats
                .iter()
                .find(|f| f.is_srgb())
                .copied()
                .unwrap_or(caps.formats[0])
        });

        // Surface config
        let size = window.inner_size();
        let scale_factor = window.scale_factor();
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: self.gpu_config.present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &surface_config);

        // GpuContext
        let gpu = GpuContext::new(
            Arc::new(device),
            Arc::new(queue),
            format,
            adapter.get_info(),
            adapter.limits(),
            size,
            scale_factor,
        );

        // Logic
        let mut logic = self.logic.take().ok_or(AppError::AlreadyRun)?;
        logic.init(&gpu)?;

        // Renderer
        let factory = self.renderer_factory.take().ok_or(AppError::AlreadyRun)?;
        let renderer = factory(&gpu, logic.render_data())?;

        // Control flow from config
        event_loop.set_control_flow((&self.config.control_flow).into());

        let mut state = RunningState {
            logic,
            renderer,
            gpu,
            window,
            window_mode: WindowMode::Windowed,
            surface,
            surface_config,
            commands: Commands::new(),
            config: self.config.clone(),
            last_frame: Instant::now(),
            fixed_accumulator: 0.0,
            last_cursor: Vec2::ZERO,
            last_mods: ModifiersState::empty(),
            scale_factor,
            last_resize: (size, scale_factor),
        };
        state.apply_window_mode(self.window_config.mode);

        self.state = Some(state);
        Ok(())
    }
}

impl<D: 'static, C: Clone + PartialEq + Eq + std::hash::Hash + 'static>
    winit::application::ApplicationHandler for App<D, C>
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(state) = self.state.as_mut() {
            state
                .surface
                .configure(&state.gpu.device, &state.surface_config);
        } else {
            if let Err(e) = self.try_init(event_loop) {
                eprintln!("App init failed: {e:?}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match &event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                let res = state.render_frame(event_loop);
                state.handle_result(event_loop, res);
                return;
            }
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    state.surface_config.width = size.width;
                    state.surface_config.height = size.height;
                    state
                        .surface
                        .configure(&state.gpu.device, &state.surface_config);
                    state.maybe_forward_resize(event_loop, *size, state.scale_factor);
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                state.scale_factor = *scale_factor;
                state.maybe_forward_resize(
                    event_loop,
                    PhysicalSize::new(state.surface_config.width, state.surface_config.height),
                    *scale_factor,
                );
            }
            WindowEvent::CursorMoved { position, .. } => {
                let logical = position.to_logical::<f32>(state.scale_factor);
                state.last_cursor = Vec2::new(logical.x, logical.y);
            }
            WindowEvent::ModifiersChanged(m) => {
                state.last_mods = m.state();
            }
            _ => {}
        }

        if let Some(ev) = super::input::translate_event(
            &event,
            state.last_cursor,
            state.last_mods,
            state.scale_factor,
        ) {
            state.commands.clear();
            let res = state.logic.handle_input(&ev, &mut state.commands);
            if state.handle_result(event_loop, res) {
                state.apply_commands(Some(event_loop));
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.as_ref() else {
            return;
        };

        let should_redraw = match state.config.control_flow {
            ControlFlow::Poll => true,
            ControlFlow::WaitUntil { .. } => state.commands.redraw_requested,
        };
        if should_redraw {
            state.window.request_redraw();
        }

        event_loop.set_control_flow((&state.config.control_flow).into());
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(state) = self.state.as_mut() {
            state.logic.on_exit();
        }
    }
}

#[derive(Debug)]
struct RunningState<D: 'static, AppCmd: Clone + PartialEq + Eq + std::hash::Hash + 'static> {
    logic: Box<dyn AppLogic<RenderData = D, AppCmd = AppCmd>>,
    renderer: Box<dyn AppRenderer<RenderData = D>>,
    gpu: GpuContext,
    window: Arc<Window>,
    window_mode: WindowMode,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    commands: Commands<AppCmd>,
    config: LoopConfig,
    last_frame: Instant,
    fixed_accumulator: f32,
    last_cursor: Vec2,
    last_mods: ModifiersState,
    scale_factor: f64,
    last_resize: (PhysicalSize<u32>, f64),
}

impl<D: 'static, U: Clone + PartialEq + Eq + std::hash::Hash + 'static> RunningState<D, U> {
    fn render_frame(&mut self, event_loop: &ActiveEventLoop) -> Result<(), AppError> {
        // ----- Timing -----
        let now = Instant::now();
        let frame_dt = (now - self.last_frame)
            .as_secs_f32()
            .min(self.config.max_frame_dt.inner());
        self.last_frame = now;

        // ----- Fixed updates -----
        self.fixed_accumulator += frame_dt;
        let mut steps = 0;
        while self.fixed_accumulator >= self.config.fixed_dt && steps < self.config.max_fixed_steps
        {
            self.commands.clear();
            self.logic
                .fixed_update(self.config.fixed_dt.inner(), &mut self.commands)?;
            self.apply_commands(Some(event_loop));
            self.fixed_accumulator -= self.config.fixed_dt;
            steps += 1;
        }
        if steps >= self.config.max_fixed_steps {
            self.fixed_accumulator = 0.;
        }

        // ----- Variable update -----
        self.commands.clear();
        self.logic.update(frame_dt, &mut self.commands)?;
        self.apply_commands(Some(event_loop));

        // ----- Acquire surface -----
        //TODO: Return a non loop breaking error?
        let surface_tex = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface
                    .configure(&self.gpu.device, &self.surface_config);
                return Ok(());
            }
            _ => return Ok(()),
        };
        let view = surface_tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // ----- Render -----
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("App Frame Encoder"),
            });
        let frame = RenderFrame::new(
            &view,
            &mut encoder,
            [
                self.surface_config.width as f32 / self.scale_factor as f32,
                self.surface_config.height as f32 / self.scale_factor as f32,
            ],
            self.scale_factor,
            frame_dt,
        );
        self.renderer.render(frame, self.logic.render_data())?;

        // ---- Submit ----
        self.gpu.queue.submit(std::iter::once(encoder.finish()));
        self.gpu.queue.present(surface_tex);
        Ok(())
    }

    fn apply_window_mode(&mut self, mode: WindowMode) {
        match mode {
            WindowMode::Windowed => {
                self.window.set_fullscreen(None);
                self.window.set_decorations(true);
            }
            WindowMode::Borderless => {
                self.window
                    .set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
            }
            WindowMode::Fullscreen => {
                let Some(monitor) = self.window.current_monitor() else {
                    eprintln!("no monitor — falling back to borderless");
                    self.window
                        .set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                    return;
                };
                let target = self.window.inner_size();
                match monitor
                    .video_modes()
                    .find(|m| m.size() == target)
                    .or_else(|| monitor.video_modes().next())
                {
                    Some(m) => self
                        .window
                        .set_fullscreen(Some(winit::window::Fullscreen::Exclusive(m))),
                    None => {
                        eprintln!("no video modes available — falling back to borderless");
                        self.window
                            .set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                    }
                }
            }
        }
        self.window_mode = mode;
    }

    fn apply_commands(&mut self, event_loop: Option<&ActiveEventLoop>) {
        if self.commands.exit_requested {
            if let Some(el) = event_loop {
                el.exit();
            }
        }
        let window_commands = self.commands.window.split_off(0);
        for cmd in window_commands {
            match cmd {
                WindowCommand::SetTitle(t) => self.window.set_title(&t),
                WindowCommand::SetCursorVisible(v) => self.window.set_cursor_visible(v),
                WindowCommand::SetSize(s) => {
                    let _ = self.window.request_inner_size(s);
                }
                WindowCommand::SetWindowMode(m) => self.apply_window_mode(m),
                WindowCommand::CycleWindowMode => self.apply_window_mode(self.window_mode.next()),
            }
        }
    }

    fn maybe_forward_resize(
        &mut self,
        event_loop: &ActiveEventLoop,
        size: PhysicalSize<u32>,
        scale: f64,
    ) {
        let key = (size, scale);
        if key == self.last_resize {
            return;
        }
        self.last_resize = key;
        let res = self.renderer.resize(size, scale);
        self.handle_result(event_loop, res);
    }

    fn handle_result(&mut self, event_loop: &ActiveEventLoop, res: Result<(), AppError>) -> bool {
        match res {
            Ok(()) => true,
            Err(e) if e.is_fatal() => {
                eprintln!("Fatal app error: {e:?}");
                event_loop.exit();
                false
            }
            Err(e) => {
                eprintln!("Recoverable app error: {e:?}");
                self.logic.on_error(&e);
                true
            }
        }
    }
}
