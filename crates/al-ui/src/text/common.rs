#![allow(unused)]
use crate::common::Align;
use al_math::{
    aabb::Aabb2d,
    vec::{Vec2, Vec4},
    EqHashf32,
};
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
};

pub const EFFECT_UNDERLINE: u32 = 1;
pub const EFFECT_STRIKE: u32 = 1 << 1;
pub const EFFECT_HIGHLIGHT: u32 = 1 << 2;
pub const EFFECT_FILL: u32 = 1 << 3;
pub const EFFECT_OUTLINE: u32 = 1 << 4;
pub const EFFECT_GLOW: u32 = 1 << 5;
pub const EFFECT_WAVE_GLYPH: u32 = 1 << 6;
pub const EFFECT_WAVE_STYLE: u32 = 1 << 7;
pub const EFFECT_BOLD: u32 = 1 << 8;
pub const EFFECT_ITALIC: u32 = 1 << 9;
pub const EFFECT_GRADIENT: u32 = 1 << 10;

/// Everything the renderer needs to draw one glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphInfo {
    /// Atlas UVs, already normalized to [0,1].
    uv_min: Vec2,
    uv_max: Vec2,
    /// Quad size in pixels at the reference em size (before scaling).
    quad_size: Vec2,
    /// Offset from pen origin to the top-left of the quad, in pixels.
    bearing: Vec2,
    /// How far to advance the pen after this glyph, in pixels.
    advance: EqHashf32,
}

impl GlyphInfo {
    pub fn new(
        uv_min: impl Into<Vec2>,
        uv_max: impl Into<Vec2>,
        quad_size: impl Into<Vec2>,
        bearing: impl Into<Vec2>,
        advance: impl Into<EqHashf32>,
    ) -> Self {
        Self {
            uv_min: uv_min.into(),
            uv_max: uv_max.into(),
            quad_size: quad_size.into(),
            bearing: bearing.into(),
            advance: advance.into(),
        }
    }

    pub fn uv_min(&self) -> Vec2 {
        self.uv_min
    }

    pub fn uv_max(&self) -> Vec2 {
        self.uv_max
    }

    pub fn quad_size(&self) -> Vec2 {
        self.quad_size
    }

    pub fn bearing(&self) -> Vec2 {
        self.bearing
    }

    pub fn advance(&self) -> EqHashf32 {
        self.advance
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TextGlobals {
    atlas_size: [f32; 2],
    msdf_edge: f32,
    time: f32,
}

impl TextGlobals {
    pub fn new(atlas_size: [f32; 2], msdf_edge: f32, time: f32) -> Self {
        Self {
            atlas_size,
            msdf_edge,
            time,
        }
    }

    pub fn atlas_size(&self) -> [f32; 2] {
        self.atlas_size
    }

    pub fn msdf_edge(&self) -> f32 {
        self.msdf_edge
    }

    pub fn time(&self) -> f32 {
        self.time
    }
}

/// A single text rendering instance with its own text, font size, position, and color.
#[derive(Clone, Debug)]
pub struct TextInstance {
    text: String,
    position: [f32; 2],
    font_handle: FontHandle,
    shape_ops: ShapeOptions,
    style: TextStyle,
}

impl TextInstance {
    pub fn new(
        text: impl Into<String>,
        position: [f32; 2],
        font_handle: FontHandle,
        shape_ops: ShapeOptions,
        style: TextStyle,
    ) -> Self {
        Self {
            text: text.into(),
            position,
            font_handle,
            shape_ops,
            style,
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn position(&self) -> [f32; 2] {
        self.position
    }

    pub fn font_handle(&self) -> FontHandle {
        self.font_handle
    }

    pub fn shape_ops(&self) -> ShapeOptions {
        self.shape_ops
    }

    pub fn style(&self) -> TextStyle {
        self.style
    }
}

#[repr(C, align(16))]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, bytemuck::Pod, bytemuck::Zeroable,
)]
pub struct TextQuad {
    min: Vec2,
    max: Vec2,
    uv_min: Vec2,
    uv_max: Vec2,
    color: Vec4,
    px_range: EqHashf32,
    baseline_y: EqHashf32,
    midline_y: EqHashf32,
    effects: u32,
}

impl TextQuad {
    pub fn new(
        min: impl Into<Vec2>,
        max: impl Into<Vec2>,
        uv_min: impl Into<Vec2>,
        uv_max: impl Into<Vec2>,
        color: impl Into<Vec4>,
        px_range: impl Into<EqHashf32>,
        baseline_y: impl Into<EqHashf32>,
        midline_y: impl Into<EqHashf32>,
        effects: u32,
    ) -> Self {
        Self {
            min: min.into(),
            max: max.into(),
            uv_min: uv_min.into(),
            uv_max: uv_max.into(),
            color: color.into(),
            px_range: px_range.into(),
            baseline_y: baseline_y.into(),
            midline_y: midline_y.into(),
            effects,
        }
    }

    pub fn min(&self) -> Vec2 {
        self.min
    }

    pub fn min_mut<F: Fn(&mut Vec2)>(&mut self, f: F) {
        f(&mut self.min)
    }

    pub fn max(&self) -> Vec2 {
        self.max
    }

    pub fn max_mut<F: Fn(&mut Vec2)>(&mut self, f: F) {
        f(&mut self.max)
    }

    pub fn uv_min(&self) -> Vec2 {
        self.uv_min
    }

    pub fn uv_min_mut<F: Fn(&mut Vec2)>(&mut self, f: F) {
        f(&mut self.uv_min)
    }

    pub fn uv_max(&self) -> Vec2 {
        self.uv_max
    }

    pub fn uv_max_mut<F: Fn(&mut Vec2)>(&mut self, f: F) {
        f(&mut self.uv_max)
    }

    pub fn color(&self) -> Vec4 {
        self.color
    }

    pub fn color_mut<F: Fn(&mut Vec4)>(&mut self, f: F) {
        f(&mut self.color)
    }

    pub fn px_range(&self) -> EqHashf32 {
        self.px_range
    }

    pub fn px_range_mut<F: Fn(EqHashf32) -> EqHashf32>(&mut self, f: F) {
        self.px_range = f(self.px_range)
    }

    pub fn baseline_y(&self) -> EqHashf32 {
        self.baseline_y
    }

    pub fn baseline_y_mut<F: Fn(EqHashf32) -> EqHashf32>(&mut self, f: F) {
        self.baseline_y = f(self.baseline_y)
    }

    pub fn midline_y(&self) -> EqHashf32 {
        self.midline_y
    }

    pub fn midline_y_mut<F: Fn(EqHashf32) -> EqHashf32>(&mut self, f: F) {
        self.midline_y = f(self.midline_y)
    }

    pub fn effects(&self) -> u32 {
        self.effects
    }

    pub fn effects_mut<F: Fn(u32) -> u32>(&mut self, f: F) {
        self.effects = f(self.effects)
    }
}

// ----- Font Registration -----
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// A font atlas with glyph metadata for rendering.
pub struct FontAtlas {
    size: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    fonts: Vec<FontEntry>,
    text_globals_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl FontAtlas {
    pub fn new(
        size: u32,
        texture: wgpu::Texture,
        view: wgpu::TextureView,
        sampler: wgpu::Sampler,
        fonts: Vec<FontEntry>,
        text_globals_buffer: wgpu::Buffer,
        bind_group: wgpu::BindGroup,
    ) -> Self {
        Self {
            size,
            texture,
            view,
            sampler,
            fonts,
            text_globals_buffer,
            bind_group,
        }
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub fn sampler(&self) -> &wgpu::Sampler {
        &self.sampler
    }

    pub fn fonts(&self) -> &[FontEntry] {
        &self.fonts
    }

    pub fn globals_buffer(&self) -> &wgpu::Buffer {
        &self.text_globals_buffer
    }

    pub fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }
}

/*REVIEW: Could use a hybrid glyph map
pub struct HybridGlyphMap {
    ascii: [Option<GlyphInfo>; 128],
    unicode: BTreeMap<char, GlyphInfo>,
}
*/
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FontEntry {
    spec: FontSpec,
    metrics: FontMetrics,
    glyphs: BTreeMap<char, GlyphInfo>,
}

impl FontEntry {
    pub fn new(spec: FontSpec, metrics: FontMetrics, glyphs: BTreeMap<char, GlyphInfo>) -> Self {
        Self {
            spec,
            metrics,
            glyphs,
        }
    }

    pub fn spec(&self) -> &FontSpec {
        &self.spec
    }

    pub fn metrics(&self) -> FontMetrics {
        self.metrics
    }

    pub fn glyphs(&self) -> &BTreeMap<char, GlyphInfo> {
        &self.glyphs
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AtlasHandle(u32);

impl AtlasHandle {
    pub fn new(atlas: u32) -> Self {
        Self(atlas)
    }

    pub fn id(&self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontHandle(AtlasHandle, u32);

impl FontHandle {
    pub fn new(atlas: AtlasHandle, font: u32) -> Self {
        Self(atlas, font)
    }

    pub fn atlas(&self) -> AtlasHandle {
        self.0
    }

    pub fn font(&self) -> u32 {
        self.1
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FontSpec {
    name: String,
    path: PathBuf,
    charset: Charset,
    em_size: EqHashf32,
}

impl FontSpec {
    pub fn new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
        charset: impl Into<Charset>,
    ) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            charset: charset.into(),
            em_size: EqHashf32::new(48.),
        }
    }

    pub fn with_em_size(mut self, em_size: impl Into<EqHashf32>) -> Self {
        self.em_size = em_size.into();
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn charset(&self) -> &Charset {
        &self.charset
    }

    pub fn em_size(&self) -> EqHashf32 {
        self.em_size
    }
}

pub const ASCII_PRINTABLE_CHARS: [char; 95] = {
    let mut arr = [' '; 95];
    let mut i = 0;
    while i < arr.len() {
        arr[i] = (0x20 + i as u8) as char;
        i += 1;
    }
    arr
};

pub const LATIN1_PRINTABLE_CHARS: [char; 191] = {
    let mut arr = [' '; 191];
    let mut i = 0;
    while i < 95 {
        arr[i] = (0x20 + i as u8) as char;
        i += 1;
    }
    i = 0;
    while i < 96 {
        arr[95 + i] = (0xA0 + i as u8) as char;
        i += 1;
    }
    arr
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Charset {
    #[default]
    Ascii,
    Latin1,
    Custom(Vec<char>),
}

impl From<Vec<char>> for Charset {
    fn from(value: Vec<char>) -> Self {
        Self::Custom(value)
    }
}

impl Charset {
    pub fn iter(&self) -> CharsetIter<'_> {
        match self {
            Charset::Ascii => CharsetIter(ASCII_PRINTABLE_CHARS.iter()),
            Charset::Latin1 => CharsetIter(LATIN1_PRINTABLE_CHARS.iter()),
            Charset::Custom(items) => CharsetIter(items.iter()),
        }
    }
}

impl<'a> IntoIterator for &'a Charset {
    type Item = &'a char;

    type IntoIter = CharsetIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct CharsetIter<'a>(std::slice::Iter<'a, char>);

impl<'a> Iterator for CharsetIter<'a> {
    type Item = &'a char;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<'a> DoubleEndedIterator for CharsetIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.next_back()
    }
}

impl ExactSizeIterator for CharsetIter<'_> {}
impl std::iter::FusedIterator for CharsetIter<'_> {}

#[derive(Debug)]
pub enum FontError {
    Io(std::io::Error),
    Parse(String),
    AtlasFull { missing: Vec<char> },
    DuplicateName(String),
    InvalidHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontMetrics {
    /// bake size
    em_size: EqHashf32,
    ascent_n: EqHashf32,
    descent_n: EqHashf32,
    line_gap_n: EqHashf32,
    cap_height_n: EqHashf32,
    x_height_n: EqHashf32,
    underline_offset_n: EqHashf32,
    underline_size_n: EqHashf32,
    strikethrough_offset_n: EqHashf32,
    strikethrough_size_n: EqHashf32,
}

impl FontMetrics {
    pub fn new(
        em_size: impl Into<EqHashf32>,
        ascent_n: impl Into<EqHashf32>,
        descent_n: impl Into<EqHashf32>,
        line_gap_n: impl Into<EqHashf32>,
        cap_height_n: impl Into<EqHashf32>,
        x_height_n: impl Into<EqHashf32>,
        underline_offset_n: impl Into<EqHashf32>,
        underline_size_n: impl Into<EqHashf32>,
        strikethrough_offset_n: impl Into<EqHashf32>,
        strikethrough_size_n: impl Into<EqHashf32>,
    ) -> Self {
        Self {
            em_size: em_size.into(),
            ascent_n: ascent_n.into(),
            descent_n: descent_n.into(),
            line_gap_n: line_gap_n.into(),
            cap_height_n: cap_height_n.into(),
            x_height_n: x_height_n.into(),
            underline_offset_n: underline_offset_n.into(),
            underline_size_n: underline_size_n.into(),
            strikethrough_offset_n: strikethrough_offset_n.into(),
            strikethrough_size_n: strikethrough_size_n.into(),
        }
    }

    pub fn em_size(&self) -> EqHashf32 {
        self.em_size
    }

    pub fn ascent_n(&self) -> EqHashf32 {
        self.ascent_n
    }

    pub fn descent_n(&self) -> EqHashf32 {
        self.descent_n
    }

    pub fn line_gap_n(&self) -> EqHashf32 {
        self.line_gap_n
    }

    pub fn cap_height_n(&self) -> EqHashf32 {
        self.cap_height_n
    }

    pub fn x_height_n(&self) -> EqHashf32 {
        self.x_height_n
    }

    pub fn underline_offset_n(&self) -> EqHashf32 {
        self.underline_offset_n
    }

    pub fn underline_size_n(&self) -> EqHashf32 {
        self.underline_size_n
    }

    pub fn strikethrough_offset_n(&self) -> EqHashf32 {
        self.strikethrough_offset_n
    }

    pub fn strikethrough_size_n(&self) -> EqHashf32 {
        self.strikethrough_size_n
    }
}

// ----- Text Shaping -----
/// Wrapping mode for text layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WrapMode {
    /// Wrap at character boundaries (breaks mid-word if needed).
    #[default]
    PerChar,
    /// Wrap at word boundaries (keeps whole words together).
    PerWord,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LineHeight {
    #[default]
    Metrics, // (ascent_n + descent_n + line_gap_n) * size_px
    Multiplier(EqHashf32), // size_px * n
    Fixed(EqHashf32),      // absolute NDC
}

pub fn px_to_ndc(px: f32, screen_height: f32) -> f32 {
    px / screen_height * 2.0
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShapeOptions {
    size_ndc: EqHashf32,          // em_size in NDC units
    max_width: Option<EqHashf32>, // NDC wrap width; None = no wrap
    wrap: WrapMode,
    line_height: LineHeight,
    align: Align,
}

impl ShapeOptions {
    pub fn new(size_ndc: impl Into<EqHashf32>) -> Self {
        Self {
            size_ndc: size_ndc.into(),
            ..Default::default()
        }
    }

    pub fn with_size_ndc(mut self, size_ndc: impl Into<EqHashf32>) -> Self {
        self.size_ndc = size_ndc.into();
        self
    }

    pub fn with_max_width(mut self, max_width: Option<impl Into<EqHashf32>>) -> Self {
        self.max_width = max_width.map(Into::into);
        self
    }

    pub fn with_wrap(mut self, wrap: WrapMode) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn with_line_height(mut self, line_height: LineHeight) -> Self {
        self.line_height = line_height;
        self
    }

    pub fn with_align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn size_ndc(&self) -> EqHashf32 {
        self.size_ndc
    }

    pub fn size_ndc_mut<F: Fn(EqHashf32) -> EqHashf32>(&mut self, f: F) {
        self.size_ndc = f(self.size_ndc);
    }

    pub fn max_width(&self) -> Option<EqHashf32> {
        self.max_width
    }

    pub fn max_width_mut<F: Fn(&mut Option<EqHashf32>)>(&mut self, f: F) {
        f(&mut self.max_width);
    }

    pub fn wrap(&self) -> WrapMode {
        self.wrap
    }

    pub fn wrap_mode_mut<F: Fn(WrapMode) -> WrapMode>(&mut self, f: F) {
        self.wrap = f(self.wrap);
    }

    pub fn line_height(&self) -> LineHeight {
        self.line_height
    }

    pub fn line_height_mut<F: Fn(LineHeight) -> LineHeight>(&mut self, f: F) {
        self.line_height = f(self.line_height);
    }

    pub fn align(&self) -> Align {
        self.align
    }

    pub fn align_mut<F: Fn(Align) -> Align>(&mut self, f: F) {
        self.align = f(self.align);
    }
}

/// A shaped, laid-out text — reusable across frames.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShapedText {
    quads: Vec<TextQuad>,
    effects: Vec<TextEffect>,
    cursor_stops: Vec<EqHashf32>,
    bounds: Aabb2d,
    line_count: usize,
    atlas: AtlasHandle,
}

impl ShapedText {
    pub fn new(
        quads: Vec<TextQuad>,
        effects: Vec<TextEffect>,
        cursor_stops: Vec<EqHashf32>,
        bounds: Aabb2d,
        line_count: usize,
        atlas: AtlasHandle,
    ) -> Self {
        Self {
            quads,
            effects,
            cursor_stops,
            bounds,
            line_count,
            atlas,
        }
    }

    pub fn quads(&self) -> &[TextQuad] {
        &self.quads
    }

    pub fn effects(&self) -> &[TextEffect] {
        &self.effects
    }

    pub fn cursor_stops(&self) -> &[EqHashf32] {
        &self.cursor_stops
    }

    pub fn bounds(&self) -> Aabb2d {
        self.bounds
    }

    pub fn line_count(&self) -> usize {
        self.line_count
    }

    pub fn atlas(&self) -> AtlasHandle {
        self.atlas
    }
}

// ----- Text Style -----
#[repr(C, align(16))]
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    bytemuck::Pod,
    bytemuck::Zeroable,
)]
pub struct TextEffect {
    outline_color: Vec4,
    glow_color: Vec4,
    gradient_color: Vec4,
    strike_color: Vec4,
    underline_color: Vec4,
    highlight_color: Vec4,
    outline_width: EqHashf32,
    glow_width: EqHashf32,
    underline_thickness: EqHashf32,
    strike_thickness: EqHashf32,
    //REVIEW: this is unused, whole glyph quad highlights
    highlight_thickness: EqHashf32,
    bold_width: EqHashf32,
    skew: EqHashf32,
    glyph_wave_amp: EqHashf32,
    glyph_wave_freq: EqHashf32,
    glyph_wave_speed: EqHashf32,
    style_wave_amp: EqHashf32,
    style_wave_freq: EqHashf32,
    style_wave_speed: EqHashf32,
    _pad: [EqHashf32; 3],
}

impl TextEffect {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn from_style(mut self, style: TextStyle) -> Self {
        style.outline.map(|spec| self.with_outline(spec));
        style.glow.map(|spec| self.with_glow(spec));
        style.glyph_wave.map(|spec| self.with_glyph_wave(spec));
        style.style_wave.map(|spec| self.with_style_wave(spec));
        style
            .highlight_color
            .map(|color| self.with_highlight_color(color));
        style
            .highlight_thickness
            .map(|thickness| self.with_highlight_thickness(thickness));
        style
            .strikethrough_color
            .map(|color| self.with_strikethrough_color(color));
        style
            .strikethrough_thickness
            .map(|thickness| self.with_strikethrough_thickness(thickness));
        style
            .underline_color
            .map(|color| self.with_underline_color(color));
        style
            .underline_thickness
            .map(|thickness| self.with_underline_thickness(thickness));
        style.bold_width.map(|width| self.with_bold_width(width));
        style.skew.map(|skew| self.with_italics(skew));
        style.gradient.map(|color| self.with_gradient(color));
        self
    }

    pub fn with_outline(&mut self, spec: OutlineSpec) {
        self.outline_color = spec.color;
        self.outline_width = spec.width_px;
    }

    pub fn with_glow(&mut self, spec: GlowSpec) {
        self.glow_color = spec.color;
        self.glow_width = spec.width_px;
    }

    pub fn with_glyph_wave(&mut self, spec: WaveSpec) {
        self.glyph_wave_amp = spec.amplitude_n;
        self.glyph_wave_freq = spec.frequency;
        self.glyph_wave_speed = spec.speed;
    }

    pub fn with_style_wave(&mut self, spec: WaveSpec) {
        self.style_wave_amp = spec.amplitude_n;
        self.style_wave_freq = spec.frequency;
        self.style_wave_speed = spec.speed;
    }

    pub fn with_highlight_color(&mut self, color: Vec4) {
        self.highlight_color = color;
    }

    pub fn with_highlight_thickness(&mut self, thickness: EqHashf32) {
        self.highlight_thickness = thickness;
    }

    pub fn with_strikethrough_color(&mut self, color: Vec4) {
        self.strike_color = color;
    }

    pub fn with_strikethrough_thickness(&mut self, thickness: EqHashf32) {
        self.strike_thickness = thickness;
    }

    pub fn with_underline_color(&mut self, color: Vec4) {
        self.underline_color = color;
    }

    pub fn with_underline_thickness(&mut self, thickness: EqHashf32) {
        self.underline_thickness = thickness;
    }

    pub fn with_bold_width(&mut self, width: EqHashf32) {
        self.bold_width = width;
    }

    pub fn with_italics(&mut self, skew: EqHashf32) {
        self.skew = skew;
    }

    pub fn with_gradient(&mut self, color: Vec4) {
        self.gradient_color = color;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStyle {
    color: Option<Vec4>,
    effects: u32,
    outline: Option<OutlineSpec>,
    glow: Option<GlowSpec>,
    glyph_wave: Option<WaveSpec>,
    style_wave: Option<WaveSpec>,
    highlight_color: Option<Vec4>,
    highlight_thickness: Option<EqHashf32>,
    strikethrough_color: Option<Vec4>,
    strikethrough_thickness: Option<EqHashf32>,
    underline_color: Option<Vec4>,
    underline_thickness: Option<EqHashf32>,
    bold_width: Option<EqHashf32>,
    skew: Option<EqHashf32>,
    gradient: Option<Vec4>,
}

impl TextStyle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_fill(mut self, color: Option<impl Into<Vec4>>) -> Self {
        if color.is_some() {
            self.effects |= EFFECT_FILL;
        } else {
            self.effects &= !EFFECT_FILL;
        }
        self.color = color.map(Into::into);
        self
    }

    pub fn with_outline(mut self, outline: Option<OutlineSpec>) -> Self {
        if outline.is_some() {
            self.effects |= EFFECT_OUTLINE;
        } else {
            self.effects &= !EFFECT_OUTLINE;
        }
        self.outline = outline;
        self
    }

    pub fn with_glow(mut self, glow: Option<GlowSpec>) -> Self {
        if glow.is_some() {
            self.effects |= EFFECT_GLOW;
        } else {
            self.effects &= !EFFECT_GLOW;
        }
        self.glow = glow;
        self
    }

    pub fn with_glyph_wave(mut self, wave: Option<WaveSpec>) -> Self {
        if wave.is_some() {
            self.effects |= EFFECT_WAVE_GLYPH;
        } else {
            self.effects &= !EFFECT_WAVE_GLYPH;
        }
        self.glyph_wave = wave;
        self
    }

    pub fn with_style_wave(mut self, wave: Option<WaveSpec>) -> Self {
        if wave.is_some() {
            self.effects |= EFFECT_WAVE_STYLE;
        } else {
            self.effects &= !EFFECT_WAVE_STYLE;
        }
        self.style_wave = wave;
        self
    }

    pub fn with_highlight_color(mut self, color: Option<impl Into<Vec4>>) -> Self {
        if color.is_some() {
            self.effects |= EFFECT_HIGHLIGHT;
        } else {
            self.effects &= !EFFECT_HIGHLIGHT;
        }
        self.highlight_color = color.map(Into::into);
        self
    }

    pub fn with_highlight_thickness(mut self, thickness: Option<f32>) -> Self {
        if thickness.is_some() {
            self.effects |= EFFECT_HIGHLIGHT;
        } else {
            self.effects &= !EFFECT_HIGHLIGHT;
        }
        self.highlight_thickness = thickness.map(EqHashf32::new);
        self
    }

    pub fn with_underline_color(mut self, color: Option<impl Into<Vec4>>) -> Self {
        if color.is_some() {
            self.effects |= EFFECT_UNDERLINE;
        } else {
            self.effects &= !EFFECT_UNDERLINE;
        }
        self.underline_color = color.map(Into::into);
        self
    }

    pub fn with_underline_thickness(mut self, thickness: Option<f32>) -> Self {
        if thickness.is_some() {
            self.effects |= EFFECT_UNDERLINE;
        } else {
            self.effects &= !EFFECT_UNDERLINE;
        }
        self.underline_thickness = thickness.map(EqHashf32::new);
        self
    }

    pub fn with_strikethrough_color(mut self, color: Option<impl Into<Vec4>>) -> Self {
        if color.is_some() {
            self.effects |= EFFECT_STRIKE;
        } else {
            self.effects &= !EFFECT_STRIKE;
        }
        self.strikethrough_color = color.map(Into::into);
        self
    }

    pub fn with_strikethrough_thickness(mut self, thickness: Option<f32>) -> Self {
        if thickness.is_some() {
            self.effects |= EFFECT_STRIKE;
        } else {
            self.effects &= !EFFECT_STRIKE;
        }
        self.strikethrough_thickness = thickness.map(EqHashf32::new);
        self
    }

    pub fn with_bold(mut self, bold_width: Option<f32>) -> Self {
        if bold_width.is_some() {
            self.effects |= EFFECT_BOLD;
        } else {
            self.effects &= !EFFECT_BOLD;
        }
        self.bold_width = bold_width.map(EqHashf32::new);
        self
    }

    pub fn with_italics(mut self, skew: Option<f32>) -> Self {
        if skew.is_some() {
            self.effects |= EFFECT_ITALIC;
        } else {
            self.effects &= !EFFECT_ITALIC;
        }
        self.skew = skew.map(EqHashf32::new);
        self
    }

    pub fn with_gradient(mut self, color: Option<impl Into<Vec4>>) -> Self {
        if color.is_some() {
            self.effects |= EFFECT_GRADIENT;
        } else {
            self.effects &= !EFFECT_GRADIENT;
        }
        self.gradient = color.map(Into::into);
        self
    }

    pub fn color(&self) -> Option<Vec4> {
        self.color
    }

    pub fn effects(&self) -> u32 {
        self.effects
    }

    pub fn outline(&self) -> &Option<OutlineSpec> {
        &self.outline
    }

    pub fn glow(&self) -> &Option<GlowSpec> {
        &self.glow
    }

    pub fn glyph_wave(&self) -> &Option<WaveSpec> {
        &self.glyph_wave
    }

    pub fn style_wave(&self) -> &Option<WaveSpec> {
        &self.style_wave
    }

    pub fn highlight_color(&self) -> Option<Vec4> {
        self.highlight_color
    }

    pub fn highlight_thickness(&self) -> Option<EqHashf32> {
        self.highlight_thickness
    }

    pub fn strikethrough_color(&self) -> Option<Vec4> {
        self.strikethrough_color
    }

    pub fn strikethrough_thickness(&self) -> Option<EqHashf32> {
        self.strikethrough_thickness
    }

    pub fn underline_color(&self) -> Option<Vec4> {
        self.underline_color
    }

    pub fn underline_thickness(&self) -> Option<EqHashf32> {
        self.underline_thickness
    }

    pub fn bold_width(&self) -> Option<EqHashf32> {
        self.bold_width
    }

    pub fn italic_skew(&self) -> Option<EqHashf32> {
        self.skew
    }

    pub fn gradient(&self) -> Option<Vec4> {
        self.gradient
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OutlineSpec {
    color: Vec4,
    width_px: EqHashf32,
}

impl OutlineSpec {
    pub fn new(color: impl Into<Vec4>, width_px: f32) -> Self {
        Self {
            color: color.into(),
            width_px: EqHashf32::new(width_px),
        }
    }

    pub fn color(&self) -> Vec4 {
        self.color
    }

    pub fn width_px(&self) -> EqHashf32 {
        self.width_px
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlowSpec {
    color: Vec4,
    width_px: EqHashf32,
}

impl GlowSpec {
    pub fn new(color: impl Into<Vec4>, width_px: f32) -> Self {
        Self {
            color: color.into(),
            width_px: EqHashf32::new(width_px),
        }
    }

    pub fn color(&self) -> Vec4 {
        self.color
    }

    pub fn width_px(&self) -> EqHashf32 {
        self.width_px
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WaveSpec {
    /// in NDC units
    amplitude_n: EqHashf32,
    /// cycles per NDC unit
    frequency: EqHashf32,
    speed: EqHashf32,
}

impl WaveSpec {
    pub fn new(amplitude_n: f32, frequency: f32, speed: f32) -> Self {
        Self {
            amplitude_n: EqHashf32::new(amplitude_n),
            frequency: EqHashf32::new(frequency),
            speed: EqHashf32::new(speed),
        }
    }

    pub fn amplitude_n(&self) -> EqHashf32 {
        self.amplitude_n
    }

    pub fn frequency(&self) -> EqHashf32 {
        self.frequency
    }

    pub fn speed(&self) -> EqHashf32 {
        self.speed
    }
}
