use al_math::vec::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spacer {
    size: Vec2,
}

impl Spacer {
    pub fn new(size: impl Into<Vec2>) -> Self {
        Self { size: size.into() }
    }
}

impl crate::ui::widget::Widget for Spacer {
    fn dirty_check(&mut self) -> crate::ui::renderer::DirtyCheck {
        crate::ui::renderer::DirtyCheck::new()
    }
    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        self.size
    }
    fn update(
        &mut self,
        _: crate::ui::tree::NodeView,
        _: &mut Vec<crate::ui::renderer::UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
    }
}
