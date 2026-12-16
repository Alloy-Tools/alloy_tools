use crate::app::{
    app::{AppLogic, AppRenderer},
    config::{GpuConfig, LoopConfig, WindowConfig},
    App, AppError,
};
use std::marker::PhantomData;

pub struct AppBuilder<L: AppLogic, R: AppRenderer> {
    logic: L,
    window_config: WindowConfig,
    gpu_config: GpuConfig,
    loop_config: LoopConfig,
    _renderer: PhantomData<R>,
}

impl<L: AppLogic> AppBuilder<L, ()> {
    pub fn new(logic: L) -> Self {
        Self {
            logic,
            window_config: WindowConfig::default(),
            gpu_config: GpuConfig::default(),
            loop_config: LoopConfig::default(),
            _renderer: PhantomData,
        }
    }

    pub fn renderer<R>(self) -> AppBuilder<L, R>
    where
        R: AppRenderer<RenderData = L::RenderData>,
    {
        AppBuilder {
            logic: self.logic,
            window_config: self.window_config,
            gpu_config: self.gpu_config,
            loop_config: self.loop_config,
            _renderer: PhantomData,
        }
    }
}

impl<L: AppLogic, R: AppRenderer<RenderData = L::RenderData>> AppBuilder<L, R> {
    pub fn with_window(mut self, cfg: WindowConfig) -> Self {
        self.window_config = cfg;
        self
    }
    pub fn with_gpu(mut self, cfg: GpuConfig) -> Self {
        self.gpu_config = cfg;
        self
    }
    pub fn with_loop(mut self, cfg: LoopConfig) -> Self {
        self.loop_config = cfg;
        self
    }

    pub fn build(self) -> Result<App<L::RenderData, L::AppCmd>, AppError> {
        Ok(App::new(
            Box::new(self.logic),
            Box::new(|gpu, data| {
                R::init(gpu, data).map(|renderer| {
                    Box::new(renderer) as Box<dyn AppRenderer<RenderData = L::RenderData>>
                })
            }),
            self.window_config,
            self.gpu_config,
            self.loop_config,
            winit::event_loop::EventLoop::new()?,
        ))
    }
}
