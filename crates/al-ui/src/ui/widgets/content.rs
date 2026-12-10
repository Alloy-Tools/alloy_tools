use al_math::vec::Vec2;

use crate::ui::widget::Widget;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Content;

impl Content {
    pub fn new() -> Self {
        Self
    }
}

impl Widget for Content {
    fn dirty_check(&mut self) -> crate::ui::renderer::DirtyCheck {
        crate::ui::renderer::DirtyCheck::new()
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        Vec2::ZERO
    }

    fn update(
        &mut self,
        _: crate::ui::tree::NodeView,
        commands: &mut Vec<crate::ui::renderer::UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
    }
}
