use crate::{
    text::common::{ShapedText, TextStyle},
    ui::{
        renderer::{DirtyCheck, UiCommand},
        tree::{NodeView, UiNode},
        widget::Widget,
    },
};
use al_math::vec::{Vec2, Vec4};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tooltip {
    label: Arc<ShapedText>,
    label_cache: Arc<ShapedText>,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
    bg_color: Vec4,
    text_color: Vec4,
    padding: Vec2,
    visible: bool,
    visible_cache: bool,
    pending_check: bool,
}

impl Tooltip {
    pub fn new(label: impl Into<Arc<ShapedText>>, corner_radii: impl Into<Vec4>) -> Self {
        let label = label.into();
        let corner_radii = corner_radii.into();
        Self {
            label_cache: Arc::clone(&label),
            label,
            corner_radii: corner_radii,
            corner_radii_cache: corner_radii,
            bg_color: Vec4::new(0.05, 0.05, 0.08, 0.95),
            text_color: Vec4::ONE,
            padding: Vec2::new(8.0, 4.0),
            visible: false,
            visible_cache: false,
            pending_check: true,
        }
    }

    pub fn set_label(&mut self, label: impl Into<Arc<ShapedText>>) {
        let label = label.into();
        if !Arc::ptr_eq(&label, &self.label) {
            self.label = label;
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

    pub fn show(&mut self) {
        if !self.visible {
            self.visible = true;
            self.pending_check = true;
        }
    }

    pub fn hide(&mut self) {
        if self.visible {
            self.visible = false;
            self.pending_check = true;
        }
    }

    pub fn preferred_aabb(&self) -> Vec2 {
        self.label.bounds().size() + self.padding * 2.0
    }
}

impl Widget for Tooltip {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if !Arc::ptr_eq(&self.label, &self.label_cache) {
            self.label_cache = Arc::clone(&self.label);
            check.mark_layout_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        if self.visible != self.visible_cache {
            self.visible_cache = self.visible;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _node: &UiNode, _max: Vec2) -> Vec2 {
        self.preferred_aabb()
    }

    fn hit_test(&self, _node: &UiNode, _pos: Vec2) -> bool {
        false
    }

    fn update(
        &mut self,
        view: NodeView,
        commands: &mut Vec<UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        if !self.visible {
            return;
        }

        commands.push(UiCommand::rect(
            view.aabb,
            self.bg_color,
            self.corner_radii,
            view.clip,
        ));

        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.label),
            position: view.aabb.min + self.padding - self.label.bounds().min,
            style: TextStyle::new().with_fill(Some(self.text_color)),
            clip: view.clip,
        });
    }
}
