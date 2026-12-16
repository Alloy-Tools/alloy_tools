use winit::dpi::PhysicalSize;

use crate::app::config::WindowMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowCommand {
    SetTitle(String),
    SetSize(PhysicalSize<u32>),
    SetCursorVisible(bool),
    SetWindowMode(WindowMode),
    CycleWindowMode,
}

impl std::hash::Hash for WindowCommand {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct Commands<U: Clone + PartialEq + Eq + std::hash::Hash> {
    /// Exit the app after this frame.
    pub exit_requested: bool,
    /// Redraw the frame.
    pub redraw_requested: bool,
    /// Deferred window ops applied between frames.
    pub window: Vec<WindowCommand>,
    /// Anything the app-specific hosting code wants to intercept.
    pub user: Vec<U>,
}

impl<U: Clone + PartialEq + Eq + std::hash::Hash> Commands<U> {
    pub fn new() -> Self {
        Self {
            exit_requested: false,
            redraw_requested: false,
            window: Vec::new(),
            user: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.exit_requested = false;
        self.redraw_requested = false;
        self.window.clear();
        self.user.clear();
    }

    pub fn exit(&mut self) {
        self.exit_requested = true;
    }

    pub fn redraw(&mut self) {
        self.redraw_requested = true;
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.window.push(WindowCommand::SetTitle(title.into()));
    }

    pub fn set_cursor_visible(&mut self, v: bool) {
        self.window.push(WindowCommand::SetCursorVisible(v));
    }

    pub fn set_window_mode(&mut self, mode: WindowMode) {
        self.window.push(WindowCommand::SetWindowMode(mode));
    }

    pub fn toggle_fullscreen(&mut self) {
        self.window.push(WindowCommand::CycleWindowMode);
    }
}
