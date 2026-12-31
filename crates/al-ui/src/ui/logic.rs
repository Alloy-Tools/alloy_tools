use std::sync::Arc;

use crate::{
    common::UiError,
    text::{atlas_state::AtlasState, common::ShapedText},
    ui::{
        event::UiEvent,
        layout::{LayoutKind, LayoutParams},
        renderer::UiCommand,
        tree::{NodeId, UiTree},
        widget::WidgetBox,
    },
};
use al_math::aabb::Aabb2d;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UiLogic {
    tree: UiTree,
    pending_events: Vec<UiEvent>,
    viewport: Aabb2d,
}

impl UiLogic {
    pub fn new(viewport: Aabb2d) -> Self {
        Self {
            tree: UiTree::new(viewport),
            pending_events: Vec::new(),
            viewport,
        }
    }

    pub fn tree(&self) -> &UiTree {
        &self.tree
    }

    pub fn tree_mut(&mut self) -> &mut UiTree {
        &mut self.tree
    }

    pub fn push_event(&mut self, ev: UiEvent) {
        self.pending_events.push(ev);
    }

    pub fn route_event(&mut self, ev: UiEvent) -> Result<(), UiError> {
        self.tree.route_event(ev)
    }

    pub fn take_actions(&mut self) -> Vec<(NodeId, super::action::WidgetAction)> {
        self.tree.take_actions()
    }

    pub fn viewport(&self) -> Aabb2d {
        self.viewport
    }

    pub fn set_viewport(&mut self, vp: Aabb2d) -> Result<(), UiError> {
        self.viewport = vp;
        self.tree.mark_layout_dirty(self.tree.root_id())
    }

    pub fn create_node(&mut self, kind: LayoutKind, params: LayoutParams) -> NodeId {
        self.tree.create_node(kind, params, None, None)
    }

    pub fn create_widget(
        &mut self,
        kind: LayoutKind,
        params: LayoutParams,
        widget: impl Into<Box<dyn WidgetBox>>,
        tooltip_label: Option<Arc<ShapedText>>,
    ) -> NodeId {
        self.tree
            .create_node(kind, params, Some(widget.into()), tooltip_label)
    }

    pub fn add_child(&mut self, p: NodeId, c: NodeId) -> Result<(), UiError> {
        self.tree.add_child(p, c)
    }

    pub fn remove_child(&mut self, p: NodeId, c: NodeId) -> Result<(), UiError> {
        self.tree.remove_child(p, c)
    }

    /// Runs the full UI pipeline for a frame: events, tooltips, layout, paint, collect.
    /// Commands go in `out_commands` (caller owns it, keeps capacity across frames).
    //TODO: Only recollect commands if `run_layout` or `run_paint` make changes?
    pub fn run_frame(
        &mut self,
        dt: f32,
        atlases: &AtlasState,
        out_commands: &mut Vec<(i32, UiCommand)>,
    ) -> Result<(), UiError> {
        for ev in self.pending_events.drain(..) {
            self.tree.route_event(ev)?;
        }
        self.tree.update_tooltips(dt)?;
        self.tree.run_layout(self.viewport)?;
        self.tree.propagate_clip(None)?;
        self.tree.run_paint(atlases)?;
        self.tree.collect_commands(out_commands)?;
        Ok(())
    }
}
