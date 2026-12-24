use crate::{
    text::atlas_state::AtlasState,
    ui::{
        action::WidgetAction,
        event::{EventResult, UiEvent},
        renderer::{DirtyCheck, UiCommand},
        tree::{NodeView, UiNode},
    },
};
use al_math::vec::Vec2;
use al_structures::traits::AsAny;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OnEvent {
    result: EventResult,
    notify: bool,
    action: Option<WidgetAction>,
}

impl OnEvent {
    pub fn new(result: EventResult, notify: bool, action: Option<WidgetAction>) -> Self {
        Self {
            result,
            notify,
            action,
        }
    }

    pub fn result(&self) -> EventResult {
        self.result
    }

    pub fn notify(&self) -> bool {
        self.notify
    }

    pub fn action(&self) -> Option<WidgetAction> {
        self.action
    }
}

impl<T: Widget + 'static> From<T> for Box<dyn Widget> {
    fn from(value: T) -> Self {
        Box::new(value)
    }
}

impl<T: WidgetBox + 'static> From<T> for Box<dyn WidgetBox> {
    fn from(value: T) -> Self {
        Box::new(value)
    }
}

pub trait Widget: std::fmt::Debug + Send + Sync {
    fn dirty_check(&mut self) -> DirtyCheck;
    fn preferred_size(&self, node: &UiNode, max: Vec2) -> Vec2;
    fn content_offset(&self) -> Vec2 {
        Vec2::ZERO
    }
    fn hit_test(&self, node: &UiNode, pos: Vec2) -> bool {
        node.aabb().contains(pos)
    }
    /// Called by the tree after layout completes for this node's subtree.
    /// Return true if the widget changed (needs a dirty_check next frame).
    fn on_children_layout(&mut self, _child_sizes: &[Vec2]) -> bool {
        false
    }
    fn on_event(&mut self, _ev: &UiEvent, _view: NodeView) -> OnEvent {
        OnEvent::new(EventResult::Ignored, false, None)
    }
    fn update(&mut self, view: NodeView, commands: &mut Vec<UiCommand>, atlases: &AtlasState);
    /// Called once before the first layout runs.
    /// Widgets that need to shape text or measure metrics
    /// can do so here so they are stable from the first frame.
    fn prime(&mut self, _atlases: &AtlasState) {}
}

pub trait WidgetBox: Widget + AsAny {
    fn clone_box(&self) -> Box<dyn WidgetBox>;
    fn eq_box(&self, other: &dyn WidgetBox) -> bool;
    fn hash_box(&self, state: &mut dyn std::hash::Hasher);
}

impl<T: Widget + Clone + PartialEq + Eq + std::hash::Hash + 'static> WidgetBox for T {
    fn clone_box(&self) -> Box<dyn WidgetBox> {
        Box::new(self.clone())
    }

    fn eq_box(&self, other: &dyn WidgetBox) -> bool {
        if let Some(o) = other.as_any().downcast_ref::<T>() {
            self == o
        } else {
            false
        }
    }

    fn hash_box(&self, mut state: &mut dyn std::hash::Hasher) {
        self.hash(&mut state);
    }
}

impl Clone for Box<dyn WidgetBox> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

impl PartialEq for Box<dyn WidgetBox> {
    fn eq(&self, other: &Self) -> bool {
        self.eq_box(other.as_ref())
    }
}

impl Eq for Box<dyn WidgetBox> {}

impl std::hash::Hash for Box<dyn WidgetBox> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.hash_box(state);
    }
}
