use crate::ui::{
    action::WidgetAction,
    event::{EventResult, UiEvent},
    renderer::{DirtyCheck, UiCommand},
    tree::NodeView,
    widget::{OnEvent, Widget},
};
use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
    EqHashf32,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HueBar {
    colors: Vec<Vec4>,
    colors_cache: Vec<Vec4>,
    selected: Option<usize>,
    selected_cache: Option<usize>,
    swatch_size: EqHashf32,
    swatch_size_cache: EqHashf32,
    gap: EqHashf32,
    gap_cache: EqHashf32,
    corner_radii: Vec4,
    corner_radii_cache: Vec4,
    selected_border_color: Vec4,
    selected_border_color_cache: Vec4,
    selected_border_width: EqHashf32,
    selected_border_width_cache: EqHashf32,
    pending_check: bool,
    focus_on_click: bool,
}

impl HueBar {
    pub fn new(
        colors: Vec<Vec4>,
        swatch_size: impl Into<EqHashf32>,
        gap: impl Into<EqHashf32>,
        corner_radii: impl Into<Vec4>,
        focus_on_click: bool,
    ) -> Self {
        let swatch_size = swatch_size.into();
        let gap = gap.into();
        let corner_radii = corner_radii.into();
        Self {
            colors_cache: colors.clone(),
            colors,
            selected: None,
            selected_cache: None,
            swatch_size,
            swatch_size_cache: swatch_size,
            gap,
            gap_cache: gap,
            corner_radii,
            corner_radii_cache: corner_radii,
            selected_border_color: Vec4::ONE,
            selected_border_color_cache: Vec4::ONE,
            selected_border_width: EqHashf32::new(2.),
            selected_border_width_cache: EqHashf32::new(2.),
            pending_check: true,
            focus_on_click,
        }
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn colors(&self) -> &[Vec4] {
        &self.colors
    }

    pub fn selected_color(&self) -> Option<Vec4> {
        self.selected.and_then(|i| self.colors.get(i).copied())
    }

    pub fn set_selected(&mut self, selected: Option<usize>) {
        if self.selected != selected {
            self.selected = selected;
            self.pending_check = true;
        }
    }

    pub fn set_colors(&mut self, colors: Vec<Vec4>) {
        if self.colors != colors {
            self.colors = colors;
            self.pending_check = true;
        }
    }

    pub fn set_swatch_size(&mut self, size: impl Into<EqHashf32>) {
        let s = size.into();
        if self.swatch_size != s {
            self.swatch_size = s;
            self.pending_check = true;
        }
    }

    pub fn set_gap(&mut self, gap: impl Into<EqHashf32>) {
        let g = gap.into();
        if self.gap != g {
            self.gap = g;
            self.pending_check = true;
        }
    }

    pub fn set_corner_radii(&mut self, corner_radii: impl Into<Vec4>) {
        let c = corner_radii.into();
        if c != self.corner_radii {
            self.corner_radii = c;
            self.pending_check = true;
        }
    }

    pub fn set_selected_border_color(&mut self, color: impl Into<Vec4>) {
        let c = color.into();
        if c != self.selected_border_color {
            self.selected_border_color = c;
            self.pending_check = true;
        }
    }

    pub fn set_selected_border_width(&mut self, w: impl Into<EqHashf32>) {
        let w = w.into();
        if w != self.selected_border_width {
            self.selected_border_width = w;
            self.pending_check = true;
        }
    }

    fn swatch_at(&self, pos: Vec2, node_aabb: Aabb2d) -> Option<usize> {
        let sz = self.swatch_size.inner();
        let step = sz + self.gap.inner();
        if step <= 0. {
            return None;
        }
        let y0 = node_aabb.min.y + (node_aabb.size().y - sz) * 0.5;
        let local_y = pos.y - y0;
        if local_y < 0. || local_y > sz {
            return None;
        }
        let local_x = pos.x - node_aabb.min.x;
        if local_x < 0. {
            return None;
        }
        let idx = (local_x / step).floor() as usize;
        if idx >= self.colors.len() {
            return None;
        }
        let rel_x = local_x - idx as f32 * step;
        if rel_x <= sz {
            Some(idx)
        } else {
            None
        }
    }
}

impl Widget for HueBar {
    fn dirty_check(&mut self) -> DirtyCheck {
        let mut check = DirtyCheck::new();
        if !self.pending_check {
            return check;
        }
        self.pending_check = false;
        if self.colors.len() != self.colors_cache.len() {
            self.colors_cache = self.colors.clone();
            check.mark_layout_dirty();
        } else if self.colors != self.colors_cache {
            self.colors_cache = self.colors.clone();
            check.mark_paint_dirty();
        }
        if self.selected != self.selected_cache {
            self.selected_cache = self.selected;
            check.mark_paint_dirty();
        }
        if self.swatch_size != self.swatch_size_cache {
            self.swatch_size_cache = self.swatch_size;
            check.mark_layout_dirty();
        }
        if self.gap != self.gap_cache {
            self.gap_cache = self.gap;
            check.mark_layout_dirty();
        }
        if self.corner_radii != self.corner_radii_cache {
            self.corner_radii_cache = self.corner_radii;
            check.mark_paint_dirty();
        }
        if self.selected_border_color != self.selected_border_color_cache {
            self.selected_border_color_cache = self.selected_border_color;
            check.mark_paint_dirty();
        }
        if self.selected_border_width != self.selected_border_width_cache {
            self.selected_border_width_cache = self.selected_border_width;
            check.mark_paint_dirty();
        }
        check
    }

    fn preferred_size(
        &self,
        _node: &crate::ui::tree::UiNode,
        _max: al_math::vec::Vec2,
    ) -> al_math::vec::Vec2 {
        let n = self.colors.len() as f32;
        let sz = self.swatch_size.inner();
        let gap = self.gap.inner();
        let total_w = if n > 0. { n * sz + (n - 1.) * gap } else { 0. };
        Vec2::new(total_w, sz)
    }

    fn on_event(&mut self, ev: &UiEvent, view: NodeView) -> OnEvent {
        match ev {
            UiEvent::PointerDown { button: 0, pos } => {
                if let Some(idx) = self.swatch_at(*pos, view.aabb) {
                    if self.selected != Some(idx) {
                        self.selected = Some(idx);
                        self.pending_check = true;
                    }
                    let result = if self.focus_on_click {
                        EventResult::Focus
                    } else {
                        EventResult::Captured
                    };
                    OnEvent::new(result, true, Some(WidgetAction::Clicked))
                } else {
                    OnEvent::new(EventResult::Handled, false, None)
                }
            }
            _ => OnEvent::new(EventResult::Ignored, false, None),
        }
    }

    fn update(
        &mut self,
        view: NodeView,
        commands: &mut Vec<UiCommand>,
        _atlases: &crate::text::atlas_state::AtlasState,
    ) {
        commands.clear();

        let sz = self.swatch_size.inner();
        let step = sz + self.gap.inner();
        let bw = self.selected_border_width.inner();
        let y = view.aabb.min.y + (view.aabb.size().y - sz) * 0.5;

        // Border behind selected swatch
        if let Some(sel) = self.selected {
            if sel < self.colors.len() {
                let x = view.aabb.min.x + sel as f32 * step;
                let border_aabb = Aabb2d::new([x - bw, y - bw], [x + sz + bw, y + sz + bw]);
                commands.push(UiCommand::rect(
                    border_aabb,
                    self.selected_border_color,
                    self.corner_radii,
                    view.clip,
                ));
            }
        }

        // Swatches
        for (i, color) in self.colors.iter().enumerate() {
            let x = view.aabb.min.x + i as f32 * step;
            let swatch_aabb = Aabb2d::new([x, y], [x + sz, y + sz]);
            commands.push(UiCommand::rect(
                swatch_aabb,
                *color,
                self.corner_radii,
                view.clip,
            ));
        }
    }
}
