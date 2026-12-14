use crate::{
    text::common::{ShapedText, TextStyle},
    ui::{
        event::{EventResult, UiEvent},
        renderer::{DirtyCheck, UiCommand},
        widget::{OnEvent, Widget},
    },
};
use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
    EqHashf32,
};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Checkbox {
    label: Arc<ShapedText>,
    label_cache: Arc<ShapedText>,
    checked: bool,
    checked_cache: bool,
    hovered: bool,
    hovered_cache: bool,
    pending_check: bool,
    focus_on_click: bool,
    box_size: EqHashf32,
    box_size_cache: EqHashf32,
    gap: EqHashf32,
    gap_cache: EqHashf32,
    box_color: Vec4,
    box_color_cache: Vec4,
    checked_color: Vec4,
    checked_color_cache: Vec4,
    label_color: Vec4,
    label_color_cache: Vec4,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
}

impl Checkbox {
    pub fn new(
        label: impl Into<Arc<ShapedText>>,
        box_size: impl Into<EqHashf32>,
        gap: impl Into<EqHashf32>,
        label_color: impl Into<Vec4>,
        box_color: impl Into<Vec4>,
        checked_color: impl Into<Vec4>,
        corner_radii: impl Into<Vec4>,
        checked: bool,
        focus_on_click: bool,
    ) -> Self {
        let label = label.into();
        let box_size = box_size.into();
        let gap = gap.into();
        let label_color = label_color.into();
        let box_color = box_color.into();
        let checked_color = checked_color.into();
        let corner_radii = corner_radii.into();
        Self {
            label_cache: Arc::clone(&label),
            label,
            checked,
            checked_cache: checked,
            hovered: false,
            hovered_cache: false,
            pending_check: true,
            focus_on_click,
            box_size,
            box_size_cache: box_size,
            gap,
            gap_cache: gap,
            box_color,
            box_color_cache: box_color,
            checked_color,
            checked_color_cache: checked_color,
            label_color,
            label_color_cache: label_color,
            corner_radii,
            corner_radii_cache: corner_radii,
        }
    }

    pub fn set_label(&mut self, label: Arc<ShapedText>) {
        if !Arc::ptr_eq(&label, &self.label) {
            self.label = label;
            self.pending_check = true;
        }
    }

    pub fn set_box_size(&mut self, box_size: impl Into<EqHashf32>) {
        let s = box_size.into();
        if s != self.box_size {
            self.box_size = s;
            self.pending_check = true;
        }
    }

    pub fn set_gap(&mut self, gap: impl Into<EqHashf32>) {
        let g = gap.into();
        if g != self.gap {
            self.gap = g;
            self.pending_check = true;
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        if hovered != self.hovered {
            self.hovered = hovered;
            self.pending_check = true;
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        if checked != self.checked {
            self.checked = checked;
            self.pending_check = true;
        }
    }

    pub fn set_label_color(&mut self, label_color: impl Into<Vec4>) {
        let c = label_color.into();
        if c != self.label_color {
            self.label_color = c;
            self.pending_check = true;
        }
    }

    pub fn set_box_color(&mut self, box_color: impl Into<Vec4>) {
        let c = box_color.into();
        if c != self.box_color {
            self.box_color = c;
            self.pending_check = true;
        }
    }

    pub fn set_checked_color(&mut self, checked_color: impl Into<Vec4>) {
        let c = checked_color.into();
        if c != self.checked_color {
            self.checked_color = c;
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
}

impl Widget for Checkbox {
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
        if self.checked != self.checked_cache {
            self.checked_cache = self.checked;
            check.mark_paint_dirty();
        }
        if self.hovered != self.hovered_cache {
            self.hovered_cache = self.hovered;
            check.mark_paint_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        let label_size = self.label.bounds().size();
        let box_size = self.box_size.inner();
        Vec2::new(
            box_size + self.gap.inner() + label_size.x,
            label_size.y.max(box_size),
        )
    }

    fn on_event(
        &mut self,
        ev: &UiEvent,
        view: crate::ui::tree::NodeView,
    ) -> crate::ui::widget::OnEvent {
        match ev {
            UiEvent::CursorEntered => {
                let changed = !self.hovered;
                self.set_hovered(true);
                OnEvent::new(EventResult::Ignored, changed, None)
            }
            UiEvent::CursorLeft => {
                let changed = self.hovered;
                self.set_hovered(false);
                OnEvent::new(EventResult::Ignored, changed, None)
            }
            UiEvent::PointerDown { button: 0, pos } => {
                if view.aabb.contains(*pos) {
                    let new_checked = !self.checked;
                    self.set_checked(new_checked);
                    let result = if self.focus_on_click {
                        EventResult::Focus
                    } else {
                        EventResult::Captured
                    };
                    OnEvent::new(
                        result,
                        true,
                        Some(crate::ui::action::WidgetAction::BoolChanged(new_checked)),
                    )
                } else {
                    OnEvent::new(EventResult::Ignored, false, None)
                }
            }
            _ => OnEvent::new(EventResult::Ignored, false, None),
        }
    }

    fn update(
        &mut self,
        view: crate::ui::tree::NodeView,
        commands: &mut Vec<crate::ui::renderer::UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        let box_size = self.box_size.inner();
        let center_y = view.aabb.center().y;

        let box_min = Vec2::new(view.aabb.min.x, center_y - box_size * 0.5);
        let box_aabb = Aabb2d::new(box_min, box_min + Vec2::from(box_size));
        let box_color = if self.hovered {
            (self.box_color * 1.3).clamp(Vec4::ZERO, Vec4::ONE)
        } else {
            self.box_color
        };
        commands.push(UiCommand::rect(
            box_aabb,
            box_color,
            self.corner_radii,
            view.clip,
        ));

        if self.checked {
            let inset = box_size * 0.2;
            let check_min = box_min + Vec2::from(inset);
            let check_max = box_min + Vec2::from(box_size - inset);
            commands.push(UiCommand::rect(
                Aabb2d::new(check_min, check_max),
                self.checked_color,
                self.corner_radii,
                view.clip,
            ));
        }

        let label_bounds = self.label.bounds();
        let label_pos = Vec2::new(
            box_min.x + box_size + self.gap.inner() - label_bounds.min.x,
            center_y - label_bounds.center().y,
        );
        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.label),
            position: label_pos,
            style: TextStyle::new().with_fill(Some(self.label_color)),
            clip: view.clip,
        });
    }
}
