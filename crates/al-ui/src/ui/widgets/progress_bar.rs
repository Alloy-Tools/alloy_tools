use crate::ui::{
    renderer::{DirtyCheck, UiCommand},
    widget::Widget,
};
use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
    EqHashf32,
};

//TODO: Cache/settable colors and height?
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProgressBar {
    //TODO: Should this have settable width?
    width: EqHashf32,
    width_cache: EqHashf32,
    value: EqHashf32,
    value_cache: EqHashf32,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
    track_color: Vec4,
    fill_color: Vec4,
    height: EqHashf32,
    pending_check: bool,
}

impl ProgressBar {
    pub fn new(
        width: impl Into<EqHashf32>,
        value: impl Into<EqHashf32>,
        track_color: impl Into<Vec4>,
        fill_color: impl Into<Vec4>,
        height: impl Into<EqHashf32>,
        corner_radii: impl Into<Vec4>,
    ) -> Self {
        let width = width.into();
        let value = value.into();
        let corner_radii = corner_radii.into();
        Self {
            width,
            width_cache: width,
            value,
            value_cache: value,
            corner_radii,
            corner_radii_cache: corner_radii,
            track_color: track_color.into(),
            fill_color: fill_color.into(),
            height: height.into(),
            pending_check: true,
        }
    }

    pub fn set_width(&mut self, width: impl Into<EqHashf32>) {
        let w = width.into().max(EqHashf32::ZERO);
        if w != self.width {
            self.width = w;
            self.pending_check = true;
        }
    }

    pub fn set_value(&mut self, value: impl Into<EqHashf32>) {
        let v = value.into().clamp(EqHashf32::ZERO, EqHashf32::ONE);
        if v != self.value {
            self.value = v;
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

impl Widget for ProgressBar {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if self.width_cache != self.width {
            self.width_cache = self.width;
            check.mark_layout_dirty();
        }
        if self.value_cache != self.value {
            self.value_cache = self.value;
            check.mark_paint_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(&self, _: &crate::ui::tree::UiNode, _: Vec2) -> Vec2 {
        Vec2::new(self.width.inner(), self.height.inner())
    }

    fn update(
        &mut self,
        view: crate::ui::tree::NodeView,
        commands: &mut Vec<crate::ui::renderer::UiCommand>,
        _: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();
        let h = self.height.inner();
        let track_min = Vec2::new(view.aabb.min.x, view.aabb.center().y - h * 0.5);
        let track_max = Vec2::new(view.aabb.max.x, view.aabb.center().y + h * 0.5);

        commands.push(UiCommand::rect(
            Aabb2d::new(track_min, track_max),
            self.track_color,
            self.corner_radii,
            view.clip,
        ));

        let v = self.value.inner().clamp(0.0, 1.0);
        if v > 0. {
            let fill_max = Vec2::new(track_min.x + (track_max.x - track_min.x) * v, track_max.y);
            commands.push(UiCommand::rect(
                Aabb2d::new(track_min, fill_max),
                self.fill_color,
                self.corner_radii,
                view.clip,
            ));
        }
    }
}
