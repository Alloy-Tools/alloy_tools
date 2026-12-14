use crate::{
    text::common::{OutlineSpec, ShapedText, TextStyle},
    ui::{
        event::{EventResult, UiEvent},
        renderer::{DirtyCheck, UiCommand},
        tree::{NodeView, UiNode},
        widget::{OnEvent, Widget},
    },
};
use al_math::vec::{Vec2, Vec4};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Button {
    label: Arc<ShapedText>,
    label_cache: Arc<ShapedText>,
    padding: Vec2,
    padding_cache: Vec2,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
    color: Vec4,
    color_cache: Vec4,
    hovered: bool,
    hovered_cache: bool,
    pressed: bool,
    pressed_cache: bool,
    pending_check: bool,
    focus_on_click: bool,
}

impl Button {
    pub fn new(
        label: impl Into<Arc<ShapedText>>,
        padding: impl Into<Vec2>,
        corner_radii: impl Into<Vec4>,
        color: impl Into<Vec4>,
        focus_on_click: bool,
    ) -> Self {
        let label = label.into();
        let padding = padding.into();
        let corner_radii = corner_radii.into();
        let color = color.into();
        Self {
            label_cache: Arc::clone(&label),
            label,
            padding,
            padding_cache: padding,
            corner_radii,
            corner_radii_cache: corner_radii,
            color,
            color_cache: color,
            hovered: false,
            hovered_cache: false,
            pressed: false,
            pressed_cache: false,
            pending_check: true,
            focus_on_click,
        }
    }

    pub fn set_label(&mut self, label: Arc<ShapedText>) {
        if !Arc::ptr_eq(&label, &self.label) {
            self.label = label;
            self.pending_check = true;
        }
    }

    pub fn set_padding(&mut self, padding: impl Into<Vec2>) {
        let padding = padding.into();
        if padding != self.padding {
            self.padding = padding;
            self.pending_check = true;
        }
    }

    pub fn set_corner_radii(&mut self, corner_radii: impl Into<Vec4>) {
        let corner_radii = corner_radii.into();
        if corner_radii != self.corner_radii {
            self.corner_radii = corner_radii;
            self.pending_check = true;
        }
    }

    pub fn set_color(&mut self, color: impl Into<Vec4>) {
        let color = color.into();
        if color != self.color {
            self.color = color;
            self.pending_check = true;
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        if hovered != self.hovered {
            self.hovered = hovered;
            self.pending_check = true;
        }
    }

    pub fn set_pressed(&mut self, pressed: bool) {
        if pressed != self.pressed {
            self.pressed = pressed;
            self.pending_check = true;
        }
    }
}

impl Widget for Button {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if !Arc::ptr_eq(&self.label, &self.label_cache) {
            self.label_cache = Arc::clone(&self.label);
            check.mark_layout_dirty();
        }
        if self.padding != self.padding_cache {
            self.padding_cache = self.padding;
            check.mark_layout_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        if self.color != self.color_cache {
            self.color_cache = self.color;
            check.mark_paint_dirty();
        }
        if self.hovered != self.hovered_cache {
            self.hovered_cache = self.hovered;
            check.mark_paint_dirty();
        }
        if self.pressed != self.pressed_cache {
            self.pressed_cache = self.pressed;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _node: &UiNode, _max: Vec2) -> Vec2 {
        let text_size = self.label.bounds().size();
        Vec2::new(
            text_size.x + self.padding.x * 2.0,
            text_size.y + self.padding.y * 2.0,
        )
    }

    fn on_event(&mut self, ev: &UiEvent, view: NodeView) -> OnEvent {
        match ev {
            UiEvent::CursorEntered => {
                let changed = !self.hovered;
                self.set_hovered(true);
                OnEvent::new(EventResult::Ignored, changed, None)
            }
            UiEvent::CursorLeft => {
                let changed = self.hovered || self.pressed;
                self.set_hovered(false);
                self.set_pressed(false);
                OnEvent::new(EventResult::Ignored, changed, None)
            }
            UiEvent::PointerDown { button: 0, pos } => {
                if view.aabb.contains(*pos) {
                    self.set_pressed(true);
                    if self.focus_on_click {
                        OnEvent::new(EventResult::Focus, true, None)
                    } else {
                        OnEvent::new(EventResult::Captured, true, None)
                    }
                } else {
                    OnEvent::new(EventResult::Ignored, false, None)
                }
            }
            UiEvent::PointerUp { button: 0, pos } => {
                let was_pressed = self.pressed;
                self.set_pressed(false);
                if was_pressed && view.aabb.contains(*pos) {
                    OnEvent::new(
                        EventResult::Handled,
                        true,
                        Some(crate::ui::action::WidgetAction::Clicked),
                    )
                } else if was_pressed {
                    OnEvent::new(EventResult::Handled, true, None)
                } else {
                    OnEvent::new(EventResult::Ignored, false, None)
                }
            }
            _ => OnEvent::new(EventResult::Ignored, false, None),
        }
    }

    fn update(
        &mut self,
        view: NodeView,
        commands: &mut Vec<UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        let bg = if self.pressed {
            self.color * 0.5
        } else if self.hovered {
            (self.color * 1.5).clamp(Vec4::ZERO, Vec4::ONE)
        } else {
            self.color
        };
        commands.push(UiCommand::rect(view.aabb, bg, self.corner_radii, view.clip));

        // Center the label inside the button
        let label_size = self.label.bounds().size();
        let center = view.aabb.center();
        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.label),
            position: Vec2::new(center.x - label_size.x * 0.5, center.y - label_size.y * 0.5),
            style: TextStyle::new()
                .with_fill(Some(Vec4::ONE))
                .with_outline(Some(OutlineSpec::new([0., 0., 0., 1.], 3.))),
            clip: view.clip,
        });
    }
}
