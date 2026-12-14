use crate::ui::tree::NodeId;
use al_math::EqHashf32;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActionKind {
    Clicked,
    TextChanged,
    FloatChanged,
    BoolChanged,
    IntChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WidgetAction {
    Clicked,
    TextChanged,
    FloatChanged(EqHashf32),
    BoolChanged(bool),
    IntChanged(i32),
}

impl WidgetAction {
    pub fn kind(&self) -> ActionKind {
        match self {
            WidgetAction::Clicked => ActionKind::Clicked,
            WidgetAction::TextChanged => ActionKind::TextChanged,
            WidgetAction::FloatChanged(_) => ActionKind::FloatChanged,
            WidgetAction::BoolChanged(_) => ActionKind::BoolChanged,
            WidgetAction::IntChanged(_) => ActionKind::IntChanged,
        }
    }
}

type Handler<S> = Box<dyn FnMut(&mut S, WidgetAction)>;

//TODO: #[derive(Clone, PartialEq, Eq, Hash)]
pub struct ActionRegistry<S> {
    handlers: BTreeMap<(NodeId, ActionKind), Handler<S>>,
}

impl<S> Default for ActionRegistry<S> {
    fn default() -> Self {
        Self {
            handlers: Default::default(),
        }
    }
}

impl<S> std::fmt::Debug for ActionRegistry<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActionRegistry")
            .field("handlers", &self.handlers.len())
            .finish()
    }
}

impl<S> ActionRegistry<S> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Raw registration, handler receives the full action.
    pub fn register<F>(&mut self, id: NodeId, kind: ActionKind, f: F)
    where
        F: FnMut(&mut S, WidgetAction) + 'static,
    {
        self.handlers.insert((id, kind), Box::new(f));
    }

    pub fn on_click<F>(&mut self, id: NodeId, mut f: F)
    where
        F: FnMut(&mut S) + 'static,
    {
        self.register(id, ActionKind::Clicked, move |s, _| f(s));
    }

    pub fn on_text_change<F>(&mut self, id: NodeId, mut f: F)
    where
        F: FnMut(&mut S) + 'static,
    {
        self.register(id, ActionKind::TextChanged, move |s, _| f(s));
    }

    pub fn on_float_change<F>(&mut self, id: NodeId, mut f: F)
    where
        F: FnMut(&mut S, f32) + 'static,
    {
        self.register(id, ActionKind::FloatChanged, move |s, a| {
            if let WidgetAction::FloatChanged(v) = a {
                f(s, v.inner());
            }
        });
    }

    pub fn on_bool_change<F>(&mut self, id: NodeId, mut f: F)
    where
        F: FnMut(&mut S, bool) + 'static,
    {
        self.register(id, ActionKind::BoolChanged, move |s, a| {
            if let WidgetAction::BoolChanged(v) = a {
                f(s, v);
            }
        });
    }

    pub fn on_int_change<F>(&mut self, id: NodeId, mut f: F)
    where
        F: FnMut(&mut S, i32) + 'static,
    {
        self.register(id, ActionKind::IntChanged, move |s, a| {
            if let WidgetAction::IntChanged(v) = a {
                f(s, v);
            }
        });
    }

    pub fn unregister(&mut self, id: NodeId, kind: ActionKind) {
        self.handlers.remove(&(id, kind));
    }

    pub fn unregister_all(&mut self, id: NodeId) {
        self.handlers.retain(|(nid, _), _| *nid != id);
    }

    /// Run all matching handlers. Unknown (id, kind) pairs are silently ignored.
    pub fn dispatch(
        &mut self,
        state: &mut S,
        actions: impl IntoIterator<Item = (NodeId, WidgetAction)>,
    ) {
        for (id, action) in actions {
            if let Some(handler) = self.handlers.get_mut(&(id, action.kind())) {
                handler(state, action);
            }
        }
    }
}
