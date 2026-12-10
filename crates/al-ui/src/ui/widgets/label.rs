use crate::{
    text::common::{ShapedText, TextStyle},
    ui::{
        renderer::{DirtyCheck, UiCommand},
        tree::NodeView,
        widget::Widget,
    },
};
use al_math::vec::{Vec2, Vec4};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Label {
    shaped: Arc<ShapedText>,
    shaped_cache: Arc<ShapedText>,
    color: Vec4,
    color_cache: Vec4,
    pending_check: bool,
}

impl Label {
    pub fn new(text: impl Into<Arc<ShapedText>>, color: impl Into<Vec4>) -> Self {
        let shaped = text.into();
        let color = color.into();
        Self {
            shaped_cache: Arc::clone(&shaped),
            shaped,
            color,
            color_cache: color,
            pending_check: true,
        }
    }

    pub fn set_text(&mut self, text: Arc<ShapedText>) {
        if !Arc::ptr_eq(&text, &self.shaped) {
            self.shaped = text;
            self.pending_check = true;
        }
    }

    pub fn set_color(&mut self, color: impl Into<Vec4>) {
        let color = color.into();
        if color != self.color {
            self.color = color;
            self.pending_check = true;
        }
    }
}

impl Widget for Label {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if !Arc::ptr_eq(&self.shaped, &self.shaped_cache) {
            self.shaped_cache = Arc::clone(&self.shaped);
            check.mark_layout_dirty();
        }
        if self.color != self.color_cache {
            self.color_cache = self.color;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        self.shaped.bounds().size()
    }

    fn update(
        &mut self,
        view: NodeView,
        commands: &mut Vec<UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.shaped),
            position: view.aabb.center() - self.shaped.bounds().center(),
            style: TextStyle::new().with_fill(Some(self.color)),
            clip: view.clip,
        });
    }
}
