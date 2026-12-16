use al_math::vec::Vec2;
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Mods {
    pub fn from_state(s: winit::keyboard::ModifiersState) -> Self {
        Self {
            shift: s.shift_key(),
            ctrl: s.control_key(),
            alt: s.alt_key(),
            meta: s.super_key(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButtonId {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

impl MouseButtonId {
    pub fn id(&self) -> u16 {
        match self {
            MouseButtonId::Left => 0,
            MouseButtonId::Right => 1,
            MouseButtonId::Middle => 2,
            MouseButtonId::Back => 3,
            MouseButtonId::Forward => 4,
            MouseButtonId::Other(n) => 5u16.saturating_add((*n).min(u16::MAX - 5)),
        }
    }
}

impl From<MouseButton> for MouseButtonId {
    fn from(b: MouseButton) -> Self {
        match b {
            MouseButton::Left => Self::Left,
            MouseButton::Right => Self::Right,
            MouseButton::Middle => Self::Middle,
            MouseButton::Back => Self::Back,
            MouseButton::Forward => Self::Forward,
            MouseButton::Other(n) => Self::Other(n),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    CloseRequested,
    Resized {
        physical_size: PhysicalSize<u32>,
        scale_factor: f64,
    },
    ScaleFactorChanged(f64),
    Focused(bool),
    CursorEntered,
    CursorLeft,
    CursorMoved {
        pos: Vec2,
    },
    PointerDown {
        button: MouseButtonId,
        pos: Vec2,
    },
    PointerUp {
        button: MouseButtonId,
        pos: Vec2,
    },
    Scroll {
        delta: Vec2,
        pos: Vec2,
    },
    KeyDown {
        key: KeyCode,
        mods: Mods,
        text: Option<char>,
        repeat: bool,
    },
    KeyUp {
        key: KeyCode,
        mods: Mods,
    },
    ModifiersChanged(Mods),
}

pub fn translate_event(
    ev: &WindowEvent,
    last_cursor: Vec2,
    last_mods: ModifiersState,
    scale_factor: f64,
) -> Option<InputEvent> {
    match ev {
        WindowEvent::CloseRequested => Some(InputEvent::CloseRequested),
        WindowEvent::Resized(sz) if sz.width > 0 && sz.height > 0 => Some(InputEvent::Resized {
            physical_size: *sz,
            scale_factor,
        }),
        WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
            Some(InputEvent::ScaleFactorChanged(*scale_factor))
        }
        WindowEvent::Focused(f) => Some(InputEvent::Focused(*f)),
        WindowEvent::CursorEntered { .. } => Some(InputEvent::CursorEntered),
        WindowEvent::CursorLeft { .. } => Some(InputEvent::CursorLeft),
        WindowEvent::CursorMoved { position, .. } => {
            let logical = position.to_logical::<f32>(scale_factor);
            Some(InputEvent::CursorMoved {
                pos: Vec2::new(logical.x, logical.y),
            })
        }
        WindowEvent::MouseInput { state, button, .. } => {
            let b = MouseButtonId::from(*button);
            Some(match state {
                ElementState::Pressed => InputEvent::PointerDown {
                    button: b,
                    pos: last_cursor,
                },
                ElementState::Released => InputEvent::PointerUp {
                    button: b,
                    pos: last_cursor,
                },
            })
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let d = match delta {
                MouseScrollDelta::LineDelta(x, y) => Vec2::new(*x, *y),
                MouseScrollDelta::PixelDelta(p) => Vec2::new(p.x as f32, p.y as f32),
            };
            Some(InputEvent::Scroll {
                delta: d,
                pos: last_cursor,
            })
        }
        WindowEvent::KeyboardInput { event, .. } => {
            let key = match event.physical_key {
                PhysicalKey::Code(k) => k,
                PhysicalKey::Unidentified(_) => return None,
            };
            let mods = Mods::from_state(last_mods);
            match event.state {
                ElementState::Pressed => Some(InputEvent::KeyDown {
                    key,
                    mods,
                    text: event.text.as_ref().and_then(|t| t.chars().next()),
                    repeat: event.repeat,
                }),
                ElementState::Released => Some(InputEvent::KeyUp { key, mods }),
            }
        }
        WindowEvent::ModifiersChanged(m) => {
            Some(InputEvent::ModifiersChanged(Mods::from_state(m.state())))
        }
        _ => None,
    }
}
