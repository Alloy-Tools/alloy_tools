use crate::{
    text::{
        atlas_state::AtlasState,
        common::{FontError, FontHandle, OutlineSpec, ShapeOptions, ShapedText, TextStyle},
    },
    ui::{
        event::{EventResult, UiEvent},
        renderer::{DirtyCheck, UiCommand},
        tree::{NodeView, UiNode},
        widget::{OnEvent, Widget, WidgetAction},
    },
};
use al_math::{
    matrix::Mat2,
    sdf::Sdf2dPrim,
    vec::{Vec2, Vec4},
    EqHashf32,
};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slider {
    label: Arc<ShapedText>,
    label_cache: Arc<ShapedText>,
    value_label: Arc<ShapedText>,
    value_label_cache: Arc<ShapedText>,
    value: EqHashf32,
    value_cache: EqHashf32,
    min: EqHashf32,
    max: EqHashf32,
    hovered: bool,
    hovered_cache: bool,
    pressed: bool,
    pressed_cache: bool,
    pending_check: bool,
    precision: usize,
    shaped_value: EqHashf32,
    font: FontHandle,
    shape_ops: ShapeOptions,
    // styling
    track_color: Vec4,
    track_height: EqHashf32,
    knob_color: Vec4,
    knob_radius: EqHashf32,
    gap: EqHashf32,
    min_track_w: EqHashf32,
    value_label_max_w: Option<EqHashf32>,
    value_label_max_w_cache: Option<EqHashf32>,
}

impl Slider {
    pub fn new(
        label: impl Into<Arc<ShapedText>>,
        value_label: impl Into<Arc<ShapedText>>,
        font: FontHandle,
        shape_ops: ShapeOptions,
        value: impl Into<EqHashf32>,
        min: impl Into<EqHashf32>,
        max: impl Into<EqHashf32>,
        precision: usize,
    ) -> Self {
        let label = label.into();
        let value_label = value_label.into();
        let value = value.into();
        let min = min.into();
        let max = max.into();
        Self {
            label_cache: Arc::clone(&label),
            label,
            value_label_cache: Arc::clone(&value_label),
            value_label,
            value,
            value_cache: value,
            min,
            max,
            hovered: false,
            hovered_cache: false,
            pressed: false,
            pressed_cache: false,
            pending_check: true,
            precision,
            shaped_value: value,
            font,
            shape_ops,
            track_color: Vec4::new(0.20, 0.20, 0.25, 1.0),
            track_height: EqHashf32::new(8.),
            knob_color: Vec4::new(0.55, 0.80, 1.0, 1.0),
            knob_radius: EqHashf32::new(10.),
            gap: EqHashf32::new(15.),
            min_track_w: EqHashf32::new(80.),
            value_label_max_w: None,
            value_label_max_w_cache: None,
        }
    }

    pub fn set_label(&mut self, label: impl Into<Arc<ShapedText>>) {
        let label = label.into();
        if !Arc::ptr_eq(&label, &self.label) {
            self.label = label;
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

    pub fn set_value(&mut self, v: impl Into<EqHashf32>) {
        let v = v.into().clamp(self.min, self.max);
        if (v - self.value).abs() > 1e-6 {
            self.value = v;
            self.pending_check = true;
        }
    }

    pub fn set_value_label(&mut self, label: impl Into<Arc<ShapedText>>) {
        let label = label.into();
        if !Arc::ptr_eq(&label, &self.value_label) {
            let w = label.bounds().size().x;
            if w > self.value_label_max_w.map(|f| f.inner()).unwrap_or(0.) {
                self.value_label_max_w = Some(EqHashf32::new(w));
            }
            self.value_label = label;
            self.pending_check = true;
        }
    }

    pub fn reshape_value_label(&mut self, atlases: &AtlasState) -> Result<ShapedText, FontError> {
        atlases.shape(
            &format!("{:.*}", self.precision, self.value),
            self.font,
            self.shape_ops,
        )
    }

    pub fn value(&self) -> EqHashf32 {
        self.value
    }

    pub fn precision(&self) -> usize {
        self.precision
    }

    pub fn set_precision(&mut self, precision: usize) {
        self.precision = precision;
    }

    fn normalize(&self) -> EqHashf32 {
        if (self.max - self.min).abs() > 1e-6 {
            ((self.value - self.min) / (self.max - self.min)).clamp(EqHashf32::ZERO, EqHashf32::ONE)
        } else {
            EqHashf32::ZERO
        }
    }

    fn value_from_x(&self, x: f32, track_x0: f32, track_w: f32) -> EqHashf32 {
        let t = ((x - track_x0) / track_w.max(1e-6)).clamp(0.0, 1.0);
        let value = self.min + t * (self.max - self.min);
        let factor = 10.0f32.powi(self.precision as i32);
        EqHashf32::new((value * factor).round() / factor)
    }

    fn track_range(&self, aabb: al_math::aabb::Aabb2d) -> (EqHashf32, EqHashf32) {
        let label_w = self.label.bounds().size().x;
        let value_w = self.value_label.bounds().size().x;
        let x0 = aabb.min.x + label_w + self.gap;
        let x1 = aabb.max.x - value_w - self.gap;
        (x0, (x1 - x0).max(EqHashf32::new(0.001)))
    }
}

impl Widget for Slider {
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
        if self.value_label_max_w != self.value_label_max_w_cache {
            self.value_label_max_w_cache = self.value_label_max_w;
            check.mark_layout_dirty();
        }
        if !Arc::ptr_eq(&self.value_label, &self.value_label_cache) {
            self.value_label_cache = Arc::clone(&self.value_label);
            if self.value_label.bounds().size().x
                > self.value_label_max_w.map(|f| f.inner()).unwrap_or(0.) + 0.5
            {
                check.mark_layout_dirty();
            } else {
                check.mark_paint_dirty();
            }
        }
        if (self.value - self.value_cache).abs() > 1e-6 {
            self.value_cache = self.value;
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
        let label_size = self.label.bounds().size();
        let value_size = self.value_label.bounds().size();
        let h = label_size
            .y
            .max(value_size.y)
            .max(self.knob_radius.inner() * 2.);
        let value_w = self
            .value_label_max_w
            .map(|f| f.inner())
            .unwrap_or(value_size.x);
        Vec2::new(
            label_size.x + self.gap.inner() + self.min_track_w.inner() + self.gap.inner() + value_w,
            h,
        )
    }

    fn on_event(&mut self, ev: &UiEvent, view: NodeView) -> OnEvent {
        let aabb = view.aabb;
        let (track_x0, track_w) = self.track_range(aabb);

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
                if aabb.contains(*pos) {
                    self.set_pressed(true);
                    let new_value = self.value_from_x(pos.x, track_x0.inner(), track_w.inner());
                    let changed = (new_value - self.value).abs() > 1e-6;
                    self.set_value(new_value);
                    let action = if changed {
                        Some(WidgetAction::FloatChanged(new_value))
                    } else {
                        None
                    };
                    //TODO: add `if self.focus_on_click` for Focus option?
                    OnEvent::new(EventResult::Captured, true, action)
                } else {
                    OnEvent::new(EventResult::Ignored, false, None)
                }
            }
            UiEvent::CursorMoved { pos } if self.pressed => {
                let new_value = self.value_from_x(pos.x, track_x0.inner(), track_w.inner());
                let changed = (new_value - self.value).abs() > 1e-6;
                self.set_value(new_value);
                let action = if changed {
                    Some(WidgetAction::FloatChanged(new_value))
                } else {
                    None
                };
                //TODO: add `if self.focus_on_click` for Focus option?
                OnEvent::new(EventResult::Handled, changed, action)
            }
            UiEvent::PointerUp { button: 0, .. } => {
                let changed = self.pressed;
                self.set_pressed(false);
                OnEvent::new(EventResult::Handled, changed, None)
            }
            _ => OnEvent::new(EventResult::Ignored, false, None),
        }
    }

    fn update(&mut self, view: NodeView, commands: &mut Vec<UiCommand>, atlases: &AtlasState) {
        commands.clear();
        let aabb = view.aabb;
        let cy = aabb.center().y;
        let (track_x0, track_w) = self.track_range(aabb);

        // Reserve max width for the value label
        if self.value_label_max_w.is_none() {
            let min_s = format!("{:.*}", self.precision, self.min.inner());
            let max_s = format!("{:.*}", self.precision, self.max.inner());
            let mut max_w = self.value_label.bounds().size().x;

            if let Ok(s) = atlases.shape(&min_s, self.font, self.shape_ops) {
                max_w = max_w.max(s.bounds().size().x);
            }
            if let Ok(s) = atlases.shape(&max_s, self.font, self.shape_ops) {
                max_w = max_w.max(s.bounds().size().x);
            }

            // max_w +5% + 1 px
            self.value_label_max_w = Some(EqHashf32::new(max_w * 1.05 + 1.));
            self.pending_check = true;
        }

        // Reshape value label if the value changed since last update
        if (self.value - self.shaped_value).abs() > 1e-6 {
            let new_s = format!("{:.*}", self.precision, self.value.inner());
            let old_s = format!("{:.*}", self.precision, self.shaped_value.inner());
            if new_s != old_s {
                if let Ok(new_label) = self.reshape_value_label(atlases) {
                    self.value_label = Arc::new(new_label);
                    self.pending_check = true;
                }
            }
            self.shaped_value = self.value;
        }

        // Label (left side)
        let label_bounds = self.label.bounds();
        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.label),
            position: Vec2::new(
                aabb.min.x - label_bounds.min.x,
                cy - label_bounds.center().y,
            ),
            style: TextStyle::new()
                .with_fill(Some(Vec4::ONE))
                .with_outline(Some(OutlineSpec::new([0.0, 0.0, 0.0, 1.0], 3.0))),
            clip: view.clip,
        });

        // Track (capsule, horizontal)
        let track_color = if self.hovered {
            (self.track_color * 1.3).clamp(Vec4::ZERO, Vec4::ONE)
        } else {
            self.track_color
        };
        commands.push(UiCommand::Sdf {
            prim: Sdf2dPrim::capsule(
                Vec2::new(track_x0.inner(), cy),
                track_w.inner(),
                self.track_height.inner() * 0.5,
                Mat2::IDENTITY.to_cols_array(),
                track_color,
                track_color,
            ),
            clip: view.clip,
        });

        // Knob (circle at value position)
        let knob_x = track_x0 + self.normalize() * track_w;
        let knob_color = if self.pressed {
            self.knob_color * 0.7
        } else if self.hovered {
            (self.knob_color * 1.2).clamp(Vec4::ZERO, Vec4::ONE)
        } else {
            self.knob_color
        };
        commands.push(UiCommand::Sdf {
            prim: Sdf2dPrim::circle(
                Vec2::new(knob_x.inner(), cy),
                self.knob_radius.inner(),
                Mat2::IDENTITY.to_cols_array(),
                knob_color,
                knob_color * 0.4,
            ),
            clip: view.clip,
        });

        // Value label (right side)
        let value_bounds = self.value_label.bounds();
        commands.push(UiCommand::Text {
            shaped: Arc::clone(&self.value_label),
            position: Vec2::new(
                aabb.max.x - value_bounds.max.x,
                cy - value_bounds.center().y,
            ),
            style: TextStyle::new()
                .with_fill(Some(Vec4::ONE))
                .with_outline(Some(OutlineSpec::new([0.0, 0.0, 0.0, 1.0], 3.0))),
            clip: view.clip,
        });
    }
}
