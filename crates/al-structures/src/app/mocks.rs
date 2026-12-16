use winit::{dpi::PhysicalSize, keyboard::KeyCode};

use crate::app::{
    commands::{Commands, WindowCommand},
    config::WindowMode,
    context::{GpuContext, RenderFrame},
    input::InputEvent,
    AppError, AppLogic, AppRenderer,
};

impl AppLogic for () {
    type RenderData = ();
    type AppCmd = ();
    fn update(&mut self, _: f32, _: &mut Commands<Self::AppCmd>) -> Result<(), AppError> {
        Ok(())
    }
    fn fixed_update(&mut self, _: f32, _: &mut Commands<Self::AppCmd>) -> Result<(), AppError> {
        Ok(())
    }
    fn handle_input(
        &mut self,
        _: &InputEvent,
        _: &mut Commands<Self::AppCmd>,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn render_data(&self) -> &Self::RenderData {
        &()
    }
}

impl AppRenderer for () {
    type RenderData = ();
    fn init(_gpu: &GpuContext, _data: &Self::RenderData) -> Result<(), AppError> {
        Ok(())
    }
    fn resize(&mut self, _: PhysicalSize<u32>, _: f64) -> Result<(), AppError> {
        Ok(())
    }
    fn render(&mut self, _: RenderFrame<'_>, _: &()) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Debug)]
pub struct EchoLogic;

impl AppLogic for EchoLogic {
    type RenderData = ();
    type AppCmd = ();

    fn update(&mut self, _: f32, _: &mut Commands<()>) -> Result<(), AppError> {
        Ok(())
    }
    fn fixed_update(&mut self, _: f32, _: &mut Commands<()>) -> Result<(), AppError> {
        Ok(())
    }

    fn handle_input(&mut self, ev: &InputEvent, cmds: &mut Commands<()>) -> Result<(), AppError> {
        eprintln!("{ev:?}");
        if let InputEvent::KeyDown { key, .. } = ev {
            match key {
                KeyCode::Escape => {
                    eprintln!("Escape → exit");
                    cmds.exit();
                }
                KeyCode::KeyT => {
                    eprintln!("T → set_title");
                    cmds.set_title("Renamed via T");
                }
                KeyCode::KeyH => {
                    eprintln!("H → hide cursor");
                    cmds.set_cursor_visible(false);
                }
                KeyCode::KeyF => {
                    eprintln!("F → fullscreen");
                    cmds.window
                        .push(WindowCommand::SetWindowMode(WindowMode::Fullscreen));
                }
                KeyCode::KeyC => {
                    eprintln!("C → cycle window mode");
                    cmds.window.push(WindowCommand::CycleWindowMode);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn render_data(&self) -> &() {
        &()
    }
}

#[derive(Debug)]
pub struct ClearRenderer;

impl AppRenderer for ClearRenderer {
    type RenderData = ();

    fn init(_gpu: &GpuContext, _data: &Self::RenderData) -> Result<ClearRenderer, AppError> {
        eprintln!("ClearRenderer::init called");
        Ok(Self)
    }

    fn resize(&mut self, size: PhysicalSize<u32>, scale: f64) -> Result<(), AppError> {
        eprintln!("ClearRenderer::resize size={size:?} scale={scale}");
        Ok(())
    }

    fn render(&mut self, frame: RenderFrame<'_>, _: &()) -> Result<(), AppError> {
        let _pass = frame
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::GREEN),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        Ok(())
    }
}

#[derive(Debug)]
pub struct TimingLogic {
    updates: u32,
    fixed: u32,
    acc: f32,
    first_update: bool,
    sleep_frames: bool,
}

impl Default for TimingLogic {
    fn default() -> Self {
        Self {
            updates: Default::default(),
            fixed: Default::default(),
            acc: Default::default(),
            first_update: true,
            sleep_frames: Default::default(),
        }
    }
}

impl AppLogic for TimingLogic {
    type RenderData = ();
    type AppCmd = ();

    fn update(&mut self, dt: f32, _: &mut Commands<()>) -> Result<(), AppError> {
        if self.first_update {
            self.first_update = false;
            eprintln!("FIRST FRAME dt = {dt:.4} (should be <= 0.25)");
        }

        if self.sleep_frames {
            // Force a slow frame to test clamp
            std::thread::sleep(std::time::Duration::from_millis(300));
        }

        self.updates += 1;
        self.acc += dt;
        if self.acc >= 1.0 {
            eprintln!(
                "1s: updates={} fixed={} ratio={:.2}",
                self.updates,
                self.fixed,
                self.fixed as f32 / self.updates.max(1) as f32
            );
            self.updates = 0;
            self.fixed = 0;
            self.acc = 0.0;
        }
        Ok(())
    }

    fn fixed_update(&mut self, _: f32, _: &mut Commands<()>) -> Result<(), AppError> {
        self.fixed += 1;
        Ok(())
    }

    fn handle_input(&mut self, ev: &InputEvent, cmds: &mut Commands<()>) -> Result<(), AppError> {
        if let InputEvent::KeyDown { key, .. } = ev {
            match key {
                winit::keyboard::KeyCode::Escape => cmds.exit(),
                winit::keyboard::KeyCode::KeyS => {
                    self.sleep_frames = !self.sleep_frames;
                    eprintln!("sleep_frames = {}", self.sleep_frames);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn render_data(&self) -> &() {
        &()
    }
}

#[derive(Debug)]
pub struct SizeRenderer;

impl AppRenderer for SizeRenderer {
    type RenderData = ();

    fn init(_: &GpuContext, _: &Self::RenderData) -> Result<Self, AppError> {
        Ok(Self)
    }

    fn resize(&mut self, size: PhysicalSize<u32>, scale: f64) -> Result<(), AppError> {
        eprintln!("resize callback: {size:?} scale={scale}");
        Ok(())
    }

    fn render(&mut self, frame: RenderFrame<'_>, _: &()) -> Result<(), AppError> {
        let r = (frame.size.x as u32 % 256) as f64 / 255.0;
        let g = (frame.size.y as u32 % 256) as f64 / 255.0;
        let _pass = frame
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("size"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r,
                            g,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        Ok(())
    }
}
