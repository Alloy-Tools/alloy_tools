use crate::common::Align;
use al_math::{
    vec::{Vec2, Vec4},
    EqHashf32,
};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Constraint {
    #[default]
    Loose,
    Tight(Vec2),
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub enum LayoutKind {
    #[default]
    Row,
    Column,
    Manual(Vec2),
    Absolute,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub enum LayoutDir {
    #[default]
    Row,
    Column,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
pub struct LayoutParams {
    dir: LayoutDir,
    /// top, right, bottom, left
    padding: Vec4,
    gap: EqHashf32,
    align_cross: Align,
    justify_main: Justify,
    grow: EqHashf32,
    clip_to_self: bool,
}

impl LayoutParams {
    pub fn new(
        dir: LayoutDir,
        padding: impl Into<Vec4>,
        gap: impl Into<EqHashf32>,
        align_cross: Align,
        justify_main: Justify,
        grow: impl Into<EqHashf32>,
        clip_to_self: bool,
    ) -> Self {
        Self {
            dir,
            padding: padding.into(),
            gap: gap.into(),
            align_cross,
            justify_main,
            grow: grow.into(),
            clip_to_self,
        }
    }

    pub fn dir(&self) -> LayoutDir {
        self.dir
    }

    pub fn with_dir(mut self, dir: LayoutDir) -> Self {
        self.dir = dir;
        self
    }

    pub fn padding(&self) -> Vec4 {
        self.padding
    }

    pub fn with_padding(mut self, padding: impl Into<Vec4>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn gap(&self) -> EqHashf32 {
        self.gap
    }

    pub fn with_gap(mut self, gap: impl Into<EqHashf32>) -> Self {
        self.gap = gap.into();
        self
    }

    pub fn align_cross(&self) -> Align {
        self.align_cross
    }

    pub fn with_align_cross(mut self, align_cross: Align) -> Self {
        self.align_cross = align_cross;
        self
    }

    pub fn justify_main(&self) -> Justify {
        self.justify_main
    }

    pub fn with_justify_main(mut self, justify_main: Justify) -> Self {
        self.justify_main = justify_main;
        self
    }

    pub fn grow(&self) -> EqHashf32 {
        self.grow
    }

    pub fn with_grow(mut self, grow: impl Into<EqHashf32>) -> Self {
        self.grow = grow.into();
        self
    }

    pub fn clip_to_self(&self) -> bool {
        self.clip_to_self
    }

    pub fn with_clip_to_self(mut self, clip_to_self: bool) -> Self {
        self.clip_to_self = clip_to_self;
        self
    }
}
