use crate::{
    text::common::{ShapedText, TextStyle},
    ui::{
        renderer::{DirtyCheck, UiCommand},
        tree::{NodeView, UiNode},
        widget::{OnEvent, Widget},
    },
};
use al_math::vec::{Vec2, Vec4};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tooltip {
    label: Arc<ShapedText>,
    label_cache: Arc<ShapedText>,
    bg_color: Vec4,
    text_color: Vec4,
    padding: Vec2,
    visible: bool,
    visible_cache: bool,
    pending_check: bool,
}

impl Tooltip {
    pub fn new(label: impl Into<Arc<ShapedText>>) -> Self {
        let label = label.into();
        Self {
            label_cache: Arc::clone(&label),
            label,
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
        let mut check = DirtyCheck::default();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if !Arc::ptr_eq(&self.label, &self.label_cache) {
            self.label_cache = Arc::clone(&self.label);
            check.mark_layout_dirty();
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

    fn on_event(&mut self, _: &crate::ui::event::UiEvent, _: NodeView) -> OnEvent {
        OnEvent::new(crate::ui::event::EventResult::Ignored, false, None)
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

        commands.push(UiCommand::Quad {
            aabb: view.aabb,
            color: self.bg_color,
            clip: view.clip,
        });

        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.label),
            position: view.aabb.min + self.padding - self.label.bounds().min,
            style: TextStyle::new().with_fill(Some(self.text_color)),
            clip: view.clip,
        });
    }
}
