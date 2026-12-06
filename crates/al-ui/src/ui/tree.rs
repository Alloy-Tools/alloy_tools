use crate::{
    common::Align, text::atlas_state::AtlasState, ui::{
        event::{EventResult, UiEvent},
        layout::{Constraint, Justify, LayoutKind, LayoutParams},
        renderer::UiCommand,
        widget::{WidgetAction, WidgetBox},
    },
};
use al_math::{aabb::Aabb2d, vec::Vec2};
use al_structures::collections::stable_vec::{GenerationKey, StableVec};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(GenerationKey);

impl NodeId {
    pub fn id(&self) -> GenerationKey {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeView {
    pub aabb: Aabb2d,
    pub clip: Option<Aabb2d>,
}

impl From<&UiNode> for NodeView {
    fn from(value: &UiNode) -> Self {
        NodeView {
            aabb: value.aabb(),
            clip: value.clip(),
        }
    }
}

pub struct UiTree {
    nodes: StableVec<UiNode>,
    root: NodeId,
    hovered: Option<NodeId>,
    capture: Option<NodeId>,
    focused: Option<NodeId>,
    focus_visible: bool,
    pending_actions: Vec<(NodeId, WidgetAction)>,
}
impl UiTree {
    pub fn new(viewport: Aabb2d) -> Self {
        let mut nodes = StableVec::new();
        let root = UiNode::new(None, viewport, LayoutParams::default(), LayoutKind::Row);
        let root_id = NodeId(nodes.insert(root));
        nodes[root_id.id()].id = root_id;
        Self {
            nodes,
            root: root_id,
            hovered: None,
            capture: None,
            focused: None,
            focus_visible: false,
            pending_actions: Vec::new(),
        }
    }

    pub fn root_id(&self) -> NodeId {
        self.root
    }

    pub fn root(&self) -> &UiNode {
        &self.nodes[self.root.id()]
    }

    pub fn create_node(
        &mut self,
        kind: LayoutKind,
        params: LayoutParams,
        widget: Option<impl Into<Box<dyn WidgetBox>>>,
    ) -> NodeId {
        let interactive = widget.is_some();
        let mut node = UiNode::new(widget.map(Into::into), Aabb2d::default(), params, kind);
        node.interactive = interactive;
        let id = NodeId(self.nodes.insert(node));
        self.nodes[id.id()].id = id;
        id
    }

    /// Call when layout inputs change (size constraints, text content, children added/removed)
    pub fn mark_layout_dirty(&mut self, id: NodeId) {
        let mut cur = Some(id);
        while let Some(n) = cur {
            let node = &mut self.nodes[n.id()];
            node.layout_dirty = true;
            node.paint_dirty = true;
            cur = node.parent;
        }
    }

    /// Call when paint inputs changed but size didn't (color, hover state, stroke width)
    pub fn mark_paint_dirty(&mut self, id: NodeId) {
        let mut cur = Some(id);
        while let Some(n) = cur {
            let node = &mut self.nodes[n.id()];
            node.paint_dirty = true;
            cur = node.parent;
        }
    }

    /// Call when dirty flags might have been changed
    pub fn notify(&mut self, id: NodeId) {
        let mut cur = Some(id);
        while let Some(n) = cur {
            let node = &mut self.nodes[n.id()];
            node.check_pending = true;
            cur = node.parent;
        }
    }

    pub fn set_layout(&mut self, id: NodeId, kind: LayoutKind, params: LayoutParams) {
        if let Some(node) = self.nodes.get_mut(id.id()) {
            node.layout_params = params;
            node.layout_kind = kind;
            self.mark_layout_dirty(id);
        }
    }

    pub fn set_layout_kind(&mut self, id: NodeId, kind: LayoutKind) {
        if let Some(node) = self.nodes.get_mut(id.id()) {
            node.layout_kind = kind;
            self.mark_layout_dirty(id);
        }
    }

    pub fn set_layout_params(&mut self, id: NodeId, params: LayoutParams) {
        if let Some(node) = self.nodes.get_mut(id.id()) {
            node.layout_params = params;
            self.mark_layout_dirty(id);
        }
    }

    pub fn with_widget<W: WidgetBox, R>(
        &mut self,
        id: NodeId,
        f: impl FnOnce(&mut W) -> R,
    ) -> Option<R> {
        let node = self.nodes.get_mut(id.id())?;
        let widget = node.widget.as_mut()?;
        let result = f(widget.as_any_mut().downcast_mut::<W>()?);
        self.notify(id);
        Some(result)
    }

    pub fn add_child(&mut self, parent: NodeId, child: NodeId) {
        self.nodes[parent.id()].children.push(child);
        self.nodes[child.id()].parent = Some(parent);
        self.mark_layout_dirty(parent);
    }

    pub fn remove_child(&mut self, parent: NodeId, child: NodeId) {
        {
            let arr = &mut self.nodes[parent.id()].children;
            arr.iter()
                .position(|id| *id == child)
                .map(|pos| arr.swap_remove(pos));
        }
        self.nodes[child.id()].parent = None;
        self.mark_layout_dirty(parent);
    }

    fn set_child_aabb(&mut self, id: NodeId, new_aabb: Aabb2d) {
        let old = self.nodes[id.id()].aabb;
        if old != new_aabb {
            self.nodes[id.id()].aabb = new_aabb;
            self.nodes[id.id()].paint_dirty = true;
        }
    }

    fn hit_test_at(&self, pos: Vec2) -> Option<NodeId> {
        self.hit_test_recursive(self.root, pos)
    }

    fn hit_test_recursive(&self, id: NodeId, p: Vec2) -> Option<NodeId> {
        let node = &self.nodes[id.id()];
        if !node.aabb.contains(p) {
            return None;
        }
        for &child in node.children.iter().rev() {
            if let Some(hit) = self.hit_test_recursive(child, p) {
                return Some(hit);
            }
        }
        // No child hit, check self
        if let Some(widget) = &node.widget {
            if widget.hit_test(node, p) {
                return Some(id);
            }
        } else if node.interactive {
            return Some(id);
        }
        None
    }

    fn dispatch(&mut self, id: NodeId, ev: &UiEvent) -> EventResult {
        let key = id.id();
        let view = (&self.nodes[key]).into();
        let Some(widget) = &mut self.nodes[key].widget else {
            return EventResult::Ignored;
        };
        let on_event = widget.on_event(ev, view);
        let action = on_event.action();
        if on_event.notify() || action.is_some() {
            self.notify(id);
        }
        if let Some(act) = action {
            self.pending_actions.push((id, act));
        }
        on_event.result()
    }

    pub fn run_layout(&mut self, viewport: Aabb2d) {
        let root = self.root;
        if !self.nodes[root.id()].layout_dirty && !self.nodes[root.id()].check_pending {
            return;
        }
        self.nodes[root.id()].aabb = viewport;
        let _ = self.layout_node(root, Constraint::Tight(viewport.size()));
    }

    fn layout_node(&mut self, id: NodeId, constraint: Constraint) -> Vec2 {
        let key = id.id();
        if self.nodes[key].check_pending {
            self.nodes[key].check_pending = false;
            if let Some(widget) = self.nodes[key].widget.as_mut() {
                let check = widget.dirty_check();
                if check.layout_dirty() {
                    self.mark_layout_dirty(id);
                }
                if check.paint_dirty() {
                    self.mark_paint_dirty(id);
                }
            }
        }

        let cached_size = self.nodes[key].aabb.size();
        if !self.nodes[key].layout_dirty {
            let children = self.nodes[key].children.clone();
            // Descend only into children with check_pending (paint-only subtrees)
            for c in children {
                if self.nodes[c.id()].check_pending {
                    let _ = self.layout_node(c, Constraint::Loose);
                }
            }
            return cached_size;
        }

        let size = if self.nodes[key].children.is_empty() {
            if let Some(widget) = &self.nodes[key].widget {
                let max = match constraint {
                    Constraint::Loose => Vec2::INF,
                    Constraint::Tight(s) => s,
                };
                widget.preferred_size(&self.nodes[key], max)
            } else {
                match constraint {
                    Constraint::Loose => Vec2::ZERO,
                    Constraint::Tight(s) => s,
                }
            }
        } else {
            match self.nodes[key].layout_kind {
                LayoutKind::Row => self.layout_row(id, constraint),
                LayoutKind::Column => self.layout_column(id, constraint),
                LayoutKind::Manual(fixed_size) => fixed_size,
                LayoutKind::Absolute => cached_size,
            }
        };
        self.nodes[key].aabb.set_size(size);
        self.nodes[key].layout_dirty = false;
        size
    }

    pub fn run_paint(&mut self, atlases: &AtlasState) {
        let root = self.root;
        if !self.nodes[root.id()].paint_dirty {
            return;
        }
        self.paint_node(root, atlases);
    }

    fn paint_node(&mut self, id: NodeId, atlases: &AtlasState) {
        let key = id.id();
        if !self.nodes[key].paint_dirty {
            return;
        }
        let view = NodeView::from(&self.nodes[key]);
        let node = &mut self.nodes[key];
        if let Some(widget) = node.widget.as_mut() {
            widget.update(view, &mut node.own_commands, atlases);
        }
        self.nodes[key].paint_dirty = false;
        let children = self.nodes[key].children.clone();
        for c in children {
            self.paint_node(c, atlases);
        }
    }

    fn layout_row(&mut self, id: NodeId, constraint: Constraint) -> Vec2 {
        let key = id.id();
        let params = self.nodes[key].layout_params;
        let children = self.nodes[key].children.clone();
        let pad = params.padding();
        let origin = self.nodes[key].aabb.min;

        let child_sizes = children
            .iter()
            .map(|&c| self.layout_node(c, Constraint::Loose))
            .collect::<Vec<_>>();

        let gap = params.gap().inner();
        let gap_total = if children.len() > 1 {
            gap * (children.len() - 1) as f32
        } else {
            0.
        };

        let mut sum_fixed = 0.;
        let mut sum_grow = 0.;
        for (i, &c) in children.iter().enumerate() {
            let g = self.nodes[c.id()].layout_params.grow().inner();
            if g > 0. {
                sum_grow += g;
            } else {
                sum_fixed += child_sizes[i].x;
            }
        }

        let own_size = match constraint {
            Constraint::Tight(s) => s,
            Constraint::Loose => {
                let content_w = sum_fixed + gap_total;
                let content_h = child_sizes.iter().map(|s| s.y).fold(0., f32::max);
                Vec2::new(content_w + pad.y + pad.w, content_h + pad.x + pad.z)
            }
        };
        let inner_main = (own_size.x - pad.y - pad.w).max(0.);
        let inner_cross = (own_size.y - pad.x - pad.z).max(0.);
        let remaining = (inner_main - sum_fixed - gap_total).max(0.);
        let free = if sum_grow > 0. { 0. } else { remaining };

        let start_offset = match params.justify_main() {
            Justify::Start => 0.,
            Justify::Center => free * 0.5,
            Justify::End => free,
            Justify::SpaceBetween | Justify::SpaceAround | Justify::SpaceEvenly => todo!(),
        };

        let mut x = origin.x + pad.w + start_offset;
        for (i, &c) in children.iter().enumerate() {
            let g = self.nodes[c.id()].layout_params.grow().inner();
            let final_w = if g > 0. && sum_grow > 0. {
                remaining * (g / sum_grow)
            } else {
                child_sizes[i].x
            };
            let child_h = child_sizes[i].y;

            let cross_offset = match params.align_cross() {
                Align::Start => 0.0,
                Align::Center => ((inner_cross - child_h) * 0.5).max(0.),
                Align::End => (inner_cross - child_h).max(0.),
                Align::Stretch => todo!(),
            };

            let child_aabb = Aabb2d::new(
                Vec2::new(x, origin.y + pad.x + cross_offset),
                Vec2::new(x + final_w, origin.y + pad.x + cross_offset + child_h),
            );
            self.set_child_aabb(c, child_aabb);
            x += final_w + gap;
        }

        own_size
    }

    fn layout_column(&mut self, id: NodeId, constraint: Constraint) -> Vec2 {
        let key = id.id();
        let params = self.nodes[key].layout_params;
        let children = self.nodes[key].children.clone();
        let pad = params.padding();
        let origin = self.nodes[key].aabb.min;

        let child_sizes = children
            .iter()
            .map(|&c| self.layout_node(c, Constraint::Loose))
            .collect::<Vec<_>>();

        let gap = params.gap().inner();
        let gap_total = if children.len() > 1 {
            gap * (children.len() - 1) as f32
        } else {
            0.
        };

        let mut sum_fixed = 0.;
        let mut sum_grow = 0.;
        for (i, &c) in children.iter().enumerate() {
            let g = self.nodes[c.id()].layout_params.grow().inner();
            if g > 0. {
                sum_grow += g;
            } else {
                sum_fixed += child_sizes[i].y;
            }
        }
        let own_size = match constraint {
            Constraint::Tight(s) => s,
            Constraint::Loose => {
                let content_h = sum_fixed + gap_total;
                let content_w = child_sizes.iter().map(|s| s.x).fold(0., f32::max);
                Vec2::new(content_w + pad.y + pad.w, content_h + pad.x + pad.z)
            }
        };

        let inner_main = (own_size.y - pad.x - pad.z).max(0.);
        let inner_cross = (own_size.x - pad.y - pad.w).max(0.);

        let remaining = (inner_main - sum_fixed - gap_total).max(0.);
        let free = if sum_grow > 0. { 0. } else { remaining };

        let start_offset = match params.justify_main() {
            Justify::Start => 0.,
            Justify::Center => free * 0.5,
            Justify::End => free,
            Justify::SpaceBetween | Justify::SpaceAround | Justify::SpaceEvenly => todo!(),
        };

        let mut y = origin.y + pad.x + start_offset;
        for (i, &c) in children.iter().enumerate() {
            let g = self.nodes[c.id()].layout_params.grow().inner();
            let final_h = if g > 0. && sum_grow > 0. {
                remaining * (g / sum_grow)
            } else {
                child_sizes[i].y
            };
            let child_w = child_sizes[i].x;

            let cross_offset = match params.align_cross() {
                Align::Start => 0.,
                Align::Center => ((inner_cross - child_w) * 0.5).max(0.),
                Align::End => (inner_cross - child_w).max(0.),
                Align::Stretch => todo!(),
            };

            let child_aabb = Aabb2d::new(
                Vec2::new(origin.x + pad.w + cross_offset, y),
                Vec2::new(origin.x + pad.w + cross_offset + child_w, y + final_h),
            );
            self.set_child_aabb(c, child_aabb);
            y += final_h + gap;
        }

        own_size
    }

    pub fn propagate_clip(&mut self, parent_clip: Option<Aabb2d>) {
        self.propagate_clip_node(self.root, parent_clip);
    }

    fn propagate_clip_node(&mut self, id: NodeId, parent_clip: Option<Aabb2d>) {
        let key = id.id();
        let node_aabb = self.nodes[key].aabb;

        let effective = if self.nodes[key].layout_params.clip_to_self() {
            match parent_clip {
                Some(pc) => node_aabb.intersection(pc),
                None => Some(node_aabb),
            }
        } else {
            parent_clip
        };

        self.nodes[key].clip = effective;
        let children = self.nodes[key].children.clone();
        for c in children {
            self.propagate_clip_node(c, effective);
        }
    }

    pub fn collect_commands(&self, out: &mut Vec<UiCommand>) {
        out.clear();
        self.collect_commands_node(self.root, out);
    }

    fn collect_commands_node(&self, id: NodeId, out: &mut Vec<UiCommand>) {
        let node = &self.nodes[id.id()];
        out.extend_from_slice(&node.own_commands);
        for &c in &node.children {
            self.collect_commands_node(c, out);
        }
    }

    pub fn take_actions(&mut self) -> Vec<(NodeId, WidgetAction)> {
        std::mem::take(&mut self.pending_actions)
    }

    pub fn route_event(&mut self, ev: UiEvent) {
        if let Some(cap) = self.capture {
            let _ = self.dispatch(cap, &ev);
            if matches!(ev, UiEvent::PointerUp { .. }) {
                self.capture = None;
            }
            return;
        }

        match ev {
            UiEvent::CursorMoved { pos } | UiEvent::PointerDown { pos, .. } => {
                // Update hover state first.
                let old = self.hovered;
                let new = self.hit_test_at(pos);
                if old != new {
                    self.hovered = new;
                    if let Some(o) = old {
                        self.dispatch(o, &UiEvent::CursorLeft);
                    }
                    if let Some(n) = new {
                        self.dispatch(n, &UiEvent::CursorEntered);
                    }
                }

                // Then dispatch the actual event, walking up until Handled/Captured.
                if let Some(mut target) = new {
                    loop {
                        let result = self.dispatch(target, &ev);
                        match result {
                            EventResult::Captured => {
                                self.capture = Some(target);
                                return;
                            }
                            EventResult::Focus => {
                                self.focus_visible = true;
                                self.focused = Some(target);
                                //REVIEW: Should focus capture as well?
                                self.capture = Some(target);
                                return;
                            }
                            EventResult::Handled => return,
                            EventResult::Ignored => {
                                if let Some(p) = self.nodes[target.id()].parent {
                                    target = p;
                                } else {
                                    return;
                                }
                            }
                        }
                    }
                }
            }

            UiEvent::PointerUp { .. } => {
                if let Some(hovered) = self.hovered {
                    self.dispatch(hovered, &ev);
                }
                if let Some(focused) = self.focused {
                    if Some(focused) != self.hovered {
                        self.dispatch(focused, &ev);
                    }
                }
            }

            UiEvent::KeyDown { .. } | UiEvent::KeyUp { .. } | UiEvent::TextInput { .. } => {
                if let Some(f) = self.focused {
                    self.dispatch(f, &ev);
                }
            }
            UiEvent::Scroll { pos, .. } => {
                if let Some(mut target) = self.hit_test_at(pos) {
                    loop {
                        match self.dispatch(target, &ev) {
                            EventResult::Handled | EventResult::Captured | EventResult::Focus => {
                                return
                            }
                            EventResult::Ignored => match self.nodes[target.id()].parent {
                                Some(p) => target = p,
                                None => return,
                            },
                        }
                    }
                }
            }

            //TODO: Allow `Tab`/`Shift+Tab` focus navigation
            /*UiEvent::KeyDown {
                key: winit::keyboard::KeyCode::Tab,
                mods,
            } => {
                if mods.shift() {
                    self.backstep_focus()
                } else {
                    self.advance_focus()
                }
            }*/
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UiNode {
    id: NodeId,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    //REVIEW: Does this need Option?
    widget: Option<Box<dyn WidgetBox>>,

    // Layout
    aabb: Aabb2d,
    check_pending: bool,
    layout_dirty: bool,
    layout_params: LayoutParams,
    layout_kind: LayoutKind,

    // Paint
    own_commands: Vec<UiCommand>,
    paint_dirty: bool,

    // Interaction
    interactive: bool,
    clip: Option<Aabb2d>,
}

impl UiNode {
    pub fn new(
        widget: Option<Box<dyn WidgetBox>>,
        aabb: Aabb2d,
        layout_params: LayoutParams,
        layout_kind: LayoutKind,
    ) -> Self {
        Self {
            id: NodeId::default(),
            parent: None,
            children: Vec::new(),
            widget,
            aabb,
            check_pending: true,
            layout_dirty: true,
            layout_params,
            layout_kind,
            own_commands: Vec::new(),
            paint_dirty: true,
            interactive: false,
            clip: None,
        }
    }

    pub fn aabb(&self) -> Aabb2d {
        self.aabb
    }

    pub fn clip(&self) -> Option<Aabb2d> {
        self.clip
    }

    pub fn own_commands_mut(&mut self) -> &mut Vec<UiCommand> {
        &mut self.own_commands
    }
}
