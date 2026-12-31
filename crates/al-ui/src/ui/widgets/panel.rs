use al_math::vec::{Vec2, Vec4};

use crate::ui::{
    renderer::{DirtyCheck, UiCommand},
    tree::NodeView,
    widget::Widget,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Panel {
    color: Vec4,
    color_cache: Vec4,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
    pending_check: bool,
}

impl Panel {
    pub fn new(color: impl Into<Vec4>, corner_radii: impl Into<Vec4>) -> Self {
        let color = color.into();
        let corner_radii = corner_radii.into();
        Self {
            color,
            color_cache: color,
            corner_radii,
            corner_radii_cache: corner_radii,
            pending_check: true,
        }
    }

    pub fn set_color(&mut self, color: impl Into<Vec4>) {
        let color = color.into();
        if color != self.color {
            self.color = color;
            self.pending_check = true;
        }
    }

    pub fn set_corner_radii(&mut self, corner_radii: impl Into<Vec4>) {
        let corner_radii = corner_radii.into();
        if corner_radii != self.corner_radii {
            self.corner_radii = corner_radii;
            self.pending_check = true;
        }
    }
}

impl Widget for Panel {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if self.color != self.color_cache {
            self.color_cache = self.color;
            check.mark_paint_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        Vec2::ZERO
    }

    fn update(
        &mut self,
        view: NodeView,
        commands: &mut Vec<UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        commands.push(UiCommand::rect(
            view.aabb,
            self.color,
            self.corner_radii,
            view.clip,
        ));
    }
}
