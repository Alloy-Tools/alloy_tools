use al_math::vec::Vec2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Globals {
    resolution: Vec2,
    view_size: f32,
    _pad: f32,
}

impl Globals {
    pub fn new(resolution: Vec2, view_size: f32) -> Self {
        Self {
            resolution,
            view_size,
            _pad: 0.,
        }
    }

    pub fn resolution(&self) -> Vec2 {
        self.resolution
    }

    pub fn view_size(&self) -> f32 {
        self.view_size
    }
}
