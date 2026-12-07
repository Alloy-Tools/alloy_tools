use crate::ui::tree::NodeId;
use al_math::vec::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UiError {
    MissingNode(NodeId),
    NoWidget(NodeId),
    WrongWidgetType(NodeId),
}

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
}

impl Globals {
    pub fn new(resolution: impl Into<Vec2>) -> Self {
        Self {
            resolution: resolution.into(),
        }
    }

    pub fn resolution(&self) -> Vec2 {
        self.resolution
    }
}
