use crate::{
    text::common::{FontHandle, ShapeOptions, ShapedText, TextStyle},
    ui::{
        event::{EventResult, UiEvent},
        renderer::{DirtyCheck, UiCommand},
        widget::{OnEvent, Widget, WidgetAction},
    },
};
use al_math::{
    vec::{Vec2, Vec4},
    EqHashf32,
};
use std::sync::Arc;
use winit::keyboard::KeyCode;

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextInput {
    text: String,
    cached_text: String,
    placeholder: Arc<ShapedText>,
    font: FontHandle,
    shape_ops: ShapeOptions,
    shaped: Option<Arc<ShapedText>>,
    cursor_byte: usize,
    hovered: bool,
    hovered_cache: bool,
    focused: bool,
    focused_cache: bool,
    pending_check: bool,
    // style
    padding: Vec2,
    width: EqHashf32,
    scroll_x: EqHashf32,
    bg_color: Vec4,
    focus_color: Vec4,
    text_color: Vec4,
    cursor_color: Vec4,
}

impl TextInput {
    pub fn new(
        placeholder: impl Into<Arc<ShapedText>>,
        font: FontHandle,
        shape_ops: ShapeOptions,
        width: impl Into<EqHashf32>,
    ) -> Self {
        Self {
            text: String::new(),
            cached_text: String::new(),
            placeholder: placeholder.into(),
            font,
            shape_ops,
            shaped: None,
            cursor_byte: 0,
            hovered: false,
            hovered_cache: false,
            focused: false,
            focused_cache: false,
            pending_check: true,
            padding: Vec2::new(8., 6.),
            width: width.into(),
            scroll_x: EqHashf32::ZERO,
            bg_color: Vec4::new(0.12, 0.12, 0.15, 1.),
            focus_color: Vec4::new(0.2, 0.15, 0.35, 1.),
            text_color: Vec4::ONE,
            cursor_color: Vec4::new(0.55, 0.8, 1., 1.),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, s: impl Into<String>) {
        let s = s.into();
        if s != self.text {
            self.text = s;
            self.cursor_byte = self.text.len();
            self.pending_check = true;
        }
    }

    fn current_stops(&self) -> Option<&[EqHashf32]> {
        self.shaped.as_ref().map(|s| s.cursor_stops())
    }

    fn char_index_of_byte(&self, byte: usize) -> usize {
        self.text[..byte].chars().count()
    }
}

impl Widget for TextInput {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;

        if self.text != self.cached_text {
            self.cached_text = self.text.clone();
            self.shaped = None;
            check.mark_layout_dirty();
            check.mark_paint_dirty();
        }
        if self.hovered != self.hovered_cache {
            self.hovered_cache = self.hovered;
            check.mark_paint_dirty();
        }
        if self.focused != self.focused_cache {
            self.focused_cache = self.focused;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        let text_h = self
            .shaped
            .as_ref()
            .map(|s| s.bounds().size().y)
            .unwrap_or_else(|| self.placeholder.bounds().size().y);
        Vec2::new(
            self.width.inner() + self.padding.x * 2.0,
            text_h + self.padding.y * 2.0,
        )
    }

    fn on_event(&mut self, ev: &UiEvent, view: crate::ui::tree::NodeView) -> OnEvent {
        match ev {
            UiEvent::CursorEntered => {
                let c = !self.hovered;
                self.hovered = true;
                self.pending_check |= c;
                OnEvent::new(EventResult::Ignored, c, None)
            }
            UiEvent::CursorLeft => {
                let c = self.hovered;
                self.hovered = false;
                self.pending_check |= c;
                OnEvent::new(EventResult::Ignored, c, None)
            }
            UiEvent::PointerDown { button: 0, pos } => {
                if view.aabb.contains(*pos) {
                    let click_x = pos.x - view.aabb.min.x - self.padding.x + self.scroll_x.inner();
                    let mut best = 0;
                    let mut best_d = f32::MAX;
                    for (i, &s) in self
                        .current_stops()
                        .unwrap_or(&vec![EqHashf32::ZERO])
                        .iter()
                        .enumerate()
                    {
                        let d = (s - click_x).abs();
                        if d < best_d {
                            best_d = d;
                            best = i;
                        }
                    }

                    self.cursor_byte = self
                        .text
                        .char_indices()
                        .nth(best)
                        .map(|(b, _)| b)
                        .unwrap_or(self.text.len());
                    self.focused = true;
                    self.pending_check = true;
                    OnEvent::new(EventResult::Focus, true, None)
                } else {
                    OnEvent::new(EventResult::Ignored, false, None)
                }
            }
            UiEvent::TextInput { ch } => {
                if !self.focused {
                    return OnEvent::new(EventResult::Ignored, false, None);
                }
                self.text.insert(self.cursor_byte, *ch);
                self.cursor_byte += ch.len_utf8();
                self.pending_check = true;
                OnEvent::new(EventResult::Handled, true, Some(WidgetAction::TextChanged))
            }
            UiEvent::KeyDown { key, .. } => {
                if !self.focused {
                    return OnEvent::new(EventResult::Ignored, false, None);
                }
                match key {
                    KeyCode::Backspace => {
                        if self.cursor_byte > 0 {
                            let prev = self.text[..self.cursor_byte]
                                .char_indices()
                                .last()
                                .map(|(i, _)| i)
                                .unwrap_or(0);
                            self.text.replace_range(prev..self.cursor_byte, "");
                            self.cursor_byte = prev;
                            self.pending_check = true;
                            return OnEvent::new(
                                EventResult::Handled,
                                true,
                                Some(WidgetAction::TextChanged),
                            );
                        }
                    }
                    KeyCode::Delete => {
                        if self.cursor_byte < self.text.len() {
                            let next = self.text[self.cursor_byte..]
                                .char_indices()
                                .nth(1)
                                .map(|(i, _)| i + self.cursor_byte)
                                .unwrap_or(self.text.len());
                            self.text.replace_range(self.cursor_byte..next, "");
                            self.pending_check = true;
                            return OnEvent::new(
                                EventResult::Handled,
                                true,
                                Some(WidgetAction::TextChanged),
                            );
                        }
                    }
                    KeyCode::ArrowLeft => {
                        if self.cursor_byte > 0 {
                            self.cursor_byte = self.text[..self.cursor_byte]
                                .char_indices()
                                .last()
                                .map(|(i, _)| i)
                                .unwrap_or(0);
                            self.pending_check = true;
                        }
                        return OnEvent::new(EventResult::Handled, true, None);
                    }
                    KeyCode::ArrowRight => {
                        if self.cursor_byte < self.text.len() {
                            self.cursor_byte = self.text[self.cursor_byte..]
                                .char_indices()
                                .nth(1)
                                .map(|(i, _)| i + self.cursor_byte)
                                .unwrap_or(self.text.len());
                            self.pending_check = true;
                        }
                        return OnEvent::new(EventResult::Handled, true, None);
                    }
                    KeyCode::Home => {
                        self.cursor_byte = 0;
                        self.pending_check = true;
                        return OnEvent::new(EventResult::Handled, true, None);
                    }
                    KeyCode::End => {
                        self.cursor_byte = self.text.len();
                        self.pending_check = true;
                        return OnEvent::new(EventResult::Handled, true, None);
                    }
                    _ => {}
                }
                OnEvent::new(EventResult::Ignored, false, None)
            }
            _ => OnEvent::new(EventResult::Ignored, false, None),
        }
    }

    fn update(
        &mut self,
        view: crate::ui::tree::NodeView,
        commands: &mut Vec<UiCommand>,
        atlases: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();

        // Reshape if text changed since last frame
        if self.text != self.cached_text || self.shaped.is_none() {
            if let Ok(s) = atlases.shape(&self.text, self.font, self.shape_ops) {
                self.shaped = Some(Arc::new(s));
            }
        }

        // Background
        let bg = if self.focused {
            self.focus_color
        } else if self.hovered {
            self.bg_color * 1.2
        } else {
            self.bg_color
        };
        commands.push(UiCommand::Quad {
            aabb: view.aabb,
            color: bg,
            clip: view.clip,
        });

        let text_w = self
            .shaped
            .as_ref()
            .map(|s| s.bounds().size().x)
            .unwrap_or(0.);
        let visible_w = view.aabb.size().x - self.padding.x * 2.0;
        let cursor_x = self
            .current_stops()
            .map(|s| s[self.char_index_of_byte(self.cursor_byte).min(s.len() - 1)])
            .unwrap_or(EqHashf32::ZERO)
            .inner();

        if cursor_x - self.scroll_x < 2. {
            self.scroll_x = (cursor_x - 2.).max(0.).into();
        } else if cursor_x - self.scroll_x > visible_w - 4. {
            self.scroll_x = (cursor_x - visible_w + 4.).into();
        }
        self.scroll_x = self
            .scroll_x
            .min((text_w - visible_w).into())
            .max(EqHashf32::ZERO);

        let text_origin = Vec2::new(
            view.aabb.min.x + self.padding.x - self.scroll_x.inner(),
            view.aabb.min.y + self.padding.y,
        );

        // Text or placeholder
        let display = self.shaped.as_ref();
        let to_draw = match display {
            Some(s) if !self.text.is_empty() => s,
            _ => &self.placeholder,
        };
        let color = if self.text.is_empty() {
            Vec4::new(0.5, 0.5, 0.55, 1.0)
        } else {
            self.text_color
        };
        commands.push(UiCommand::Text {
            shaped: Arc::clone(to_draw),
            position: text_origin,
            style: TextStyle::new().with_fill(Some(color)),
            clip: view.clip,
        });

        // Cursor bar
        if self.focused {
            let empty = [EqHashf32::ZERO];
            let stops = self.current_stops().unwrap_or(&empty);
            let idx = self
                .char_index_of_byte(self.cursor_byte)
                .min(stops.len() - 1);
            let cx = text_origin.x + stops[idx];
            let cursor_h = to_draw.bounds().size().y;
            let cursor_w = 2.;
            commands.push(UiCommand::Quad {
                aabb: al_math::aabb::Aabb2d::new(
                    Vec2::new(cx.inner(), text_origin.y),
                    Vec2::new(cx.inner() + cursor_w, text_origin.y + cursor_h),
                ),
                color: self.cursor_color,
                clip: view.clip,
            });
        }
    }
}
