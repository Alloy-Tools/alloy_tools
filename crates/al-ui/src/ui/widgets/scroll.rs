use al_math::vec::Vec2;

use crate::ui::{
    event::{EventResult, UiEvent},
    renderer::DirtyCheck,
    tree::UiNode,
    widget::{OnEvent, Widget},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scroll {
    offset: Vec2,
    offset_cache: Vec2,
    content_size: Option<Vec2>,
    viewport_size: Vec2,
    pending_check: bool,
}

impl Scroll {
    pub fn new(offset: impl Into<Vec2>, content_size: Option<Vec2>) -> Self {
        let offset = offset.into();
        Scroll {
            offset,
            offset_cache: offset,
            content_size,
            viewport_size: Vec2::ZERO,
            pending_check: true,
        }
    }

    pub fn set_offset(&mut self, offset: impl Into<Vec2>) {
        let offset = offset.into();
        if offset != self.offset {
            self.offset = offset;
            self.pending_check = true;
        }
    }

    pub fn set_content_size(&mut self, size: Option<impl Into<Vec2>>) {
        let size = size.map(Into::into);
        if size != self.content_size {
            self.content_size = size;
            self.pending_check = true;
        }
    }

    pub fn clamp(&self) -> Vec2 {
        let Some(cs) = self.content_size else {
            return self.offset;
        };
        let max_x = (cs.x - self.viewport_size.x).max(0.);
        let max_y = (cs.y - self.viewport_size.y).max(0.);
        self.offset.clamp(Vec2::new(-max_x, -max_y), Vec2::ZERO)
    }
}

impl Widget for Scroll {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::default();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        let clamped = self.clamp();
        if clamped != self.offset {
            self.offset = clamped;
        }
        if self.offset != self.offset_cache {
            self.offset_cache = self.offset;
            check.mark_layout_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &UiNode, max: Vec2) -> Vec2 {
        match self.content_size {
            Some(cs) => Vec2::new(max.x.min(cs.x), max.y.min(cs.y)),
            None => max,
        }
    }

    fn content_offset(&self) -> Vec2 {
        self.offset
    }

    fn on_children_layout(&mut self, child_sizes: &[Vec2]) -> bool {
        let Some(&s) = child_sizes.first() else {
            return false;
        };
        let new_size = Some(s);
        if new_size == self.content_size {
            return false;
        }
        self.content_size = new_size;
        true
    }

    fn on_event(&mut self, ev: &UiEvent, view: crate::ui::tree::NodeView) -> OnEvent {
        self.viewport_size = view.aabb.size();
        if let UiEvent::Scroll { delta, .. } = ev {
            self.offset += *delta;
            self.pending_check = true;
            return OnEvent::new(EventResult::Handled, true, None);
        }
        OnEvent::new(EventResult::Ignored, false, None)
    }

    fn update(
        &mut self,
        _: crate::ui::tree::NodeView,
        _: &mut Vec<crate::ui::renderer::UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
    }
}
