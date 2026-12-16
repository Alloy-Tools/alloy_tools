use al_math::{aabb::Aabb2d, vec::Vec2};
use al_structures::app::input::InputEvent;
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::KeyCode,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventResult {
    #[default]
    Ignored,
    Handled,
    Focus,
    Captured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mods {
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
}

impl Mods {
    pub fn new(shift: bool, ctrl: bool, alt: bool, meta: bool) -> Self {
        Self {
            shift,
            ctrl,
            alt,
            meta,
        }
    }

    pub fn shift(&self) -> bool {
        self.shift
    }

    pub fn ctrl(&self) -> bool {
        self.ctrl
    }

    pub fn alt(&self) -> bool {
        self.alt
    }

    pub fn meta(&self) -> bool {
        self.meta
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UiEvent {
    CursorEntered,
    CursorMoved { pos: Vec2 },
    CursorLeft,
    PointerDown { button: u8, pos: Vec2 },
    PointerUp { button: u8, pos: Vec2 },
    Scroll { delta: Vec2, pos: Vec2 },
    KeyDown { key: KeyCode, mods: Mods },
    KeyUp { key: KeyCode, mods: Mods },
    TextInput { ch: char },
}

impl UiEvent {
    fn to_viewport(window_size: Vec2, viewport: Aabb2d, px: PhysicalPosition<f64>) -> Vec2 {
        let t = Vec2::new(
            if window_size.x > 0.0 {
                px.x as f32 / window_size.x
            } else {
                0.0
            },
            if window_size.y > 0.0 {
                px.y as f32 / window_size.y
            } else {
                0.0
            },
        );
        let size = viewport.size();
        Vec2::new(viewport.min.x + t.x * size.x, viewport.min.y + t.y * size.y)
    }

    pub fn from_window_event(
        ev: &WindowEvent,
        window_size: Vec2,
        viewport: Aabb2d,
        last_cursor: &mut Vec2,
        last_mods: &mut winit::keyboard::ModifiersState,
    ) -> Option<Self> {
        match ev {
            WindowEvent::CursorMoved { position, .. } => {
                let pos = UiEvent::to_viewport(window_size, viewport, *position);
                *last_cursor = pos;
                Some(UiEvent::CursorMoved { pos })
            }
            WindowEvent::CursorEntered { .. } => Some(UiEvent::CursorEntered),
            WindowEvent::CursorLeft { .. } => Some(UiEvent::CursorLeft),
            WindowEvent::MouseInput { state, button, .. } => {
                let btn = match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    _ => return None,
                };
                let pos = *last_cursor;
                Some(match state {
                    ElementState::Pressed => UiEvent::PointerDown { button: btn, pos },
                    ElementState::Released => UiEvent::PointerUp { button: btn, pos },
                })
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Vec2::new(*x, *y),
                    MouseScrollDelta::PixelDelta(p) => Vec2::new(p.x as f32, p.y as f32),
                };
                Some(UiEvent::Scroll {
                    delta: d,
                    pos: *last_cursor,
                })
            }
            WindowEvent::ModifiersChanged(mods) => {
                *last_mods = mods.state();
                None
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let mods = Mods::new(
                    last_mods.shift_key(),
                    last_mods.control_key(),
                    last_mods.alt_key(),
                    last_mods.super_key(),
                );
                if let winit::keyboard::PhysicalKey::Code(key) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            match event.text.as_ref().and_then(|t| t.chars().next()) {
                                Some(ch) if !ch.is_control() => Some(UiEvent::TextInput { ch }),
                                _ => Some(UiEvent::KeyDown { key, mods }),
                            }
                        }
                        ElementState::Released => Some(UiEvent::KeyUp { key, mods }),
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    //TODO: No TextInput event
    pub fn from_input_event(ev: &InputEvent) -> Option<Self> {
        match ev {
            //TODO: Add `Focused(bool)` arm to `UiEvent`
            InputEvent::Focused(_) => None,
            InputEvent::CursorEntered => Some(UiEvent::CursorEntered),
            InputEvent::CursorLeft => Some(UiEvent::CursorLeft),
            InputEvent::CursorMoved { pos } => Some(UiEvent::CursorMoved { pos: *pos }),
            InputEvent::PointerDown { button, pos } => Some(UiEvent::PointerDown {
                button: button.id() as u8,
                pos: *pos,
            }),
            InputEvent::PointerUp { button, pos } => Some(UiEvent::PointerUp {
                button: button.id() as u8,
                pos: *pos,
            }),
            InputEvent::Scroll { delta, pos } => Some(UiEvent::Scroll {
                delta: *delta,
                pos: *pos,
            }),
            InputEvent::KeyDown {
                key, mods, text, ..
            } => {
                if let Some(ch) = text {
                    if !ch.is_control() {
                        return Some(UiEvent::TextInput { ch: *ch });
                    }
                }
                Some(UiEvent::KeyDown {
                    key: *key,
                    mods: Mods {
                        shift: mods.shift,
                        ctrl: mods.ctrl,
                        alt: mods.alt,
                        meta: mods.meta,
                    },
                })
            }
            InputEvent::KeyUp { key, mods } => Some(UiEvent::KeyUp {
                key: *key,
                mods: Mods {
                    shift: mods.shift,
                    ctrl: mods.ctrl,
                    alt: mods.alt,
                    meta: mods.meta,
                },
            }),
            _ => None,
        }
    }
}
