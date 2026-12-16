use al_math::EqHashf32;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WindowMode {
    #[default]
    Windowed,
    Borderless,
    Fullscreen,
}

impl WindowMode {
    pub fn next(&self) -> Self {
        match self {
            WindowMode::Windowed => WindowMode::Borderless,
            WindowMode::Borderless => WindowMode::Fullscreen,
            WindowMode::Fullscreen => WindowMode::Windowed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WindowConfig {
    pub title: String,
    pub size: (u32, u32),
    pub min_size: Option<(u32, u32)>,
    pub mode: WindowMode,
    pub resizable: bool,
    pub decorations: bool,
    pub transparent: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Title".into(),
            size: (1280, 720),
            min_size: None,
            mode: WindowMode::Windowed,
            resizable: true,
            decorations: true,
            transparent: false,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct GpuConfig {
    pub format: Option<wgpu::TextureFormat>,
    pub power_preference: wgpu::PowerPreference,
    pub present_mode: wgpu::PresentMode,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub enum ControlFlow {
    #[default]
    /// Render continuously; rely on present() blocking for pacing (use with AutoVsync).
    Poll,
    /// Sleep until the next frame deadline. Use with AutoNoVsync / Immediate.
    WaitUntil { target_dt: EqHashf32 },
}

impl From<&ControlFlow> for winit::event_loop::ControlFlow {
    fn from(value: &ControlFlow) -> Self {
        match value {
            ControlFlow::Poll => winit::event_loop::ControlFlow::Poll,
            ControlFlow::WaitUntil { target_dt } => winit::event_loop::ControlFlow::WaitUntil(
                std::time::Instant::now() + std::time::Duration::from_secs_f32(target_dt.inner()),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LoopConfig {
    pub fixed_dt: EqHashf32,
    pub max_frame_dt: EqHashf32,
    pub max_fixed_steps: u32,
    pub control_flow: ControlFlow,
}

impl Default for LoopConfig {
    fn default() -> Self {
        Self {
            fixed_dt: EqHashf32::new(1. / 60.),
            max_frame_dt: EqHashf32::new(0.25),
            max_fixed_steps: 5,
            control_flow: ControlFlow::default(),
        }
    }
}
