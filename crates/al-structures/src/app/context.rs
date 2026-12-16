use al_math::{vec::Vec2, EqHashf32, EqHashf64};
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct RenderFrame<'a> {
    pub view: &'a wgpu::TextureView,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub size: Vec2,
    pub scale_factor: EqHashf64,
    pub dt: EqHashf32,
}

impl<'a> RenderFrame<'a> {
    pub fn new(
        view: &'a wgpu::TextureView,
        encoder: &'a mut wgpu::CommandEncoder,
        size: impl Into<Vec2>,
        scale_factor: impl Into<EqHashf64>,
        dt: impl Into<EqHashf32>,
    ) -> Self {
        Self {
            view,
            encoder,
            size: size.into(),
            scale_factor: scale_factor.into(),
            dt: dt.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GpuContext {
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    pub format: wgpu::TextureFormat,
    pub adapter_info: wgpu::AdapterInfo,
    pub limits: wgpu::Limits,
    pub initial_physical_size: winit::dpi::PhysicalSize<u32>,
    pub initial_scale_factor: EqHashf64,
}

impl GpuContext {
    pub fn new(
        device: impl Into<Arc<wgpu::Device>>,
        queue: impl Into<Arc<wgpu::Queue>>,
        format: wgpu::TextureFormat,
        adapter_info: wgpu::AdapterInfo,
        limits: wgpu::Limits,
        initial_physical_size: winit::dpi::PhysicalSize<u32>,
        initial_scale_factor: impl Into<EqHashf64>,
    ) -> Self {
        Self {
            device: device.into(),
            queue: queue.into(),
            format,
            adapter_info,
            limits,
            initial_physical_size,
            initial_scale_factor: initial_scale_factor.into(),
        }
    }

    pub fn initial_logical_size(&self) -> Vec2 {
        let ls = self
            .initial_physical_size
            .to_logical::<f32>(self.initial_scale_factor.inner());
        Vec2::new(ls.width, ls.height)
    }
    pub fn initial_physical_size(&self) -> Vec2 {
        Vec2::new(
            self.initial_physical_size.width as f32,
            self.initial_physical_size.height as f32,
        )
    }
}
