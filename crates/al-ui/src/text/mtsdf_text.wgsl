struct TextQuad {
    min: vec2<f32>,
    max: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    color: vec4<f32>,
    px_range: f32,
    baseline_y: f32,
    midline_y: f32,
    effects: u32,
}

struct TextEffect {
    outline_color: vec4<f32>,
    glow_color: vec4<f32>,
    gradient_color: vec4<f32>,
    strike_color: vec4<f32>,
    underline_color: vec4<f32>,
    highlight_color: vec4<f32>,
    outline_width: f32,
    glow_width: f32,
    underline_thickness: f32,
    strike_thickness: f32,
    highlight_thickness: f32,
    bold_width: f32,
    skew: f32,
    glyph_wave_amp: f32,
    glyph_wave_freq: f32,
    glyph_wave_speed: f32,
    style_wave_amp: f32,
    style_wave_freq: f32,
    style_wave_speed: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
}

struct TextGlobals {
    atlas_size: vec2<f32>,
    msdf_edge: f32,
    time: f32,
}

struct Globals {
    resolution: vec2<f32>,
}

fn msdf_median(sample: vec3<f32>) -> f32 {
    return max(min(sample.r, sample.g), min(max(sample.r, sample.g), sample.b));
}

struct TextVsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @interpolate(flat)
    @location(1) instance_idx: u32,
    @location(2) ndc_x: f32,
    @location(3) pixel_y: f32,
    @interpolate(flat)
    @location(4) uv_per_ndc_y: f32,
}

@group(0) @binding(0)
var<storage, read> text_quads: array<TextQuad>;
@group(0) @binding(1)
var text_atlas: texture_2d<f32>;
@group(0) @binding(2)
var text_atlas_sampler: sampler;
@group(0) @binding(3)
var<uniform> text_globals: TextGlobals;
@group(0) @binding(4)
var<storage, read> text_effects: array<TextEffect>;
@group(0) @binding(5)
var<uniform> ui_globals: Globals;

@vertex
fn vs_text(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> TextVsOut {
    let quad = text_quads[ii];

    // Six vertices per quad (two triangles spanning [0,1]^2 in local quad space).
    var corners = array<vec2<f32>, 6>(
            vec2<f32>(0.0, 0.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(0.0, 1.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(1.0, 1.0),
            vec2<f32>(0.0, 1.0),
        );
    var uvs = array<vec2<f32>, 6>(
            vec2<f32>(0.0, 0.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(0.0, 1.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(1.0, 1.0),
            vec2<f32>(0.0, 1.0),
        );

    let c = corners[vi];
    let pos_px = mix(quad.min, quad.max, c);
    let uv_atlas = mix(quad.uv_min, quad.uv_max, c);

    var skew = 0.;
    if (quad.effects & EFFECT_ITALIC) != 0u {
        skew = text_effects[ii].skew;
    }
    let skewed_x = pos_px.x + (pos_px.y - quad.baseline_y) * skew;

    let ndc_x = skewed_x / ui_globals.resolution.x * 2.0 - 1.0;
    let ndc_y = 1.0 - pos_px.y / ui_globals.resolution.y * 2.0;

    // Direct clip space - no camera transform at all.
    var out: TextVsOut;
    out.clip = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.uv = uv_atlas;
    out.instance_idx = ii;
    out.ndc_x = ndc_x;
    out.pixel_y = pos_px.y;
    let quad_h_ndc = quad.max.y - quad.min.y;
    let uv_h = quad.uv_max.y - quad.uv_min.y;
    out.uv_per_ndc_y = select(0., uv_h / quad_h_ndc, quad_h_ndc > 1e-6);
    return out;
}

@fragment
fn fs_text(in: TextVsOut) -> @location(0) vec4<f32> {
    let quad = text_quads[in.instance_idx];
    let s = textureSampleLevel(text_atlas, text_atlas_sampler, in.uv, 0.0);

    let msd = msdf_median(s.rgb);
    let disagree = (msd > text_globals.msdf_edge) != (s.a > text_globals.msdf_edge);
    let sd = select(msd, s.a, disagree);

    let dx_texels = dpdx(in.uv) * text_globals.atlas_size;
    let dy_texels = dpdy(in.uv) * text_globals.atlas_size;
    let texels_per_px = sqrt(dot(dx_texels, dy_texels) + dot(dy_texels, dy_texels));

    let screen_px_range = quad.px_range / max(texels_per_px, 1e-6);
    let alpha = clamp(screen_px_range * (sd - text_globals.msdf_edge) + 0.5, 0.0, 1.0);

    let color = quad.color;
    return vec4<f32>(color.rgb, color.a * alpha);
}

const EFFECT_UNDERLINE: u32 = 1u;
const EFFECT_STRIKETHROUGH: u32 = 1u << 1u;
const EFFECT_HIGHLIGHT: u32 = 1u << 2u;
const EFFECT_FILL: u32 = 1u << 3u;
const EFFECT_OUTLINE: u32 = 1u << 4u;
const EFFECT_GLOW: u32 = 1u << 5u;
const EFFECT_WAVE_GLYPH: u32 = 1u << 6u;
const EFFECT_WAVE_STYLE: u32 = 1u << 7u;
const EFFECT_BOLD: u32 = 1u << 8u;
const EFFECT_ITALIC: u32 = 1u << 9u;
const EFFECT_GRADIENT: u32 = 1u << 10u;

// Effect defaults for `fs_text`
const UNDERLINE_COLOR: vec4<f32> = vec4(0.0, 0.0, 0.0, 1.0);
const STRIKE_COLOR: vec4<f32> = vec4(0.0, 0.0, 0.0, 1.0);
const HIGHLIGHT_COLOR: vec4<f32> = vec4(1.0, 1.0, 0.0, 0.5);
const OUTLINE_COLOR: vec4<f32> = vec4(0.0, 0.0, 0.0, 0.5);
const GLOW_COLOR: vec4<f32> = vec4(1., 1., 0., 0.8);
//REQUIRED: atlas padding ≥ max(OUTLINE_WIDTH, GLOW_WIDTH)
const OUTLINE_WIDTH: f32 = 2.0; // screen px
const GLOW_WIDTH: f32 = 10.0; // screen px
const WAVE_SPEED: f32 = 1.;
const WAVE_FREQ: f32 = 100.;
const WAVE_AMP: f32 = 0.005;

@fragment
fn fs_effect_text(in: TextVsOut) -> @location(0) vec4<f32> {
    let quad = text_quads[in.instance_idx];
    let effects = quad.effects;
    let edge = text_globals.msdf_edge;

    var uv = in.uv;
    var e = TextEffect();
    var style_wave_y = 0.;
    if effects != 0u {
        e = text_effects[in.instance_idx];
        if (effects & EFFECT_WAVE_STYLE) != 0 {
            style_wave_y =
                sin(in.ndc_x * e.style_wave_freq + text_globals.time * e.style_wave_speed)
                * e.style_wave_amp;
        }
    }

    // Decorations (no texture sample)
    if (effects & EFFECT_UNDERLINE) != 0u
        && in_underline_band(in.pixel_y, style_wave_y, quad.baseline_y, e.underline_thickness) {
        return e.underline_color;
    }
    if (effects & EFFECT_STRIKETHROUGH) != 0u
        && in_strike_band(in.pixel_y, style_wave_y, quad.midline_y, e.strike_thickness) {
        return e.strike_color;
    }

    var color = vec4<f32>(0.0);
    if (effects & EFFECT_HIGHLIGHT) != 0u {
        color = e.highlight_color;
    }

    if (effects & EFFECT_WAVE_GLYPH) != 0 {
        uv
            .y += (sin(in.ndc_x * e.glyph_wave_freq + text_globals.time * e.glyph_wave_speed)
                * e.glyph_wave_amp) * in.uv_per_ndc_y;
    }
    // Shared sample
    let s = textureSampleLevel(text_atlas, text_atlas_sampler, uv, 0.0);
    let msd = msdf_median(s.rgb);
    let disagree = (msd > edge) != (s.a > edge);
    let sd = select(msd, s.a, disagree);

    let dx_texels = dpdx(in.uv) * text_globals.atlas_size;
    let dy_texels = dpdy(in.uv) * text_globals.atlas_size;
    let texels_per_px = sqrt(dot(dx_texels, dy_texels) + dot(dy_texels, dy_texels));
    let texel_scale = texels_per_px / quad.px_range;
    let hw = 0.5 * texel_scale;
    let bold_width = select(0., e.bold_width * texel_scale, (effects & EFFECT_BOLD) != 0u);
    let inner = smoothstep(edge - hw, edge + hw, sd + bold_width);

    if (effects & EFFECT_GLOW) != 0u {
        let glow_color = e.glow_color;
        let w = e.glow_width * texel_scale;
        let t = clamp((sd - (edge - w)) / max(w, 1e-6), 0.0, 1.0);
        let a = glow_color.a * t;
        if a > 0.001 {
            color = mix(color, vec4(glow_color.rgb, 1.), a);
        }
    }
    if (effects & EFFECT_OUTLINE) != 0u {
        let outline_color = e.outline_color;
        let w = e.outline_width * texel_scale;
        let outer = smoothstep(edge - w - hw, edge - w + hw, sd);
        let a = outer * (1.0 - inner) * outline_color.a;
        if a > 0.001 {
            color = mix(color, vec4(outline_color.rgb, 1.), a);
        }
    }
    if (effects & EFFECT_FILL) != 0u {
        let grad = select(
                0.,
                clamp((in.uv.y - quad.uv_min.y) / (quad.uv_max.y - quad.uv_min.y), 0., 1.),
                (effects & EFFECT_GRADIENT) != 0u,
            );
        let a = inner * mix(quad.color.a, e.gradient_color.a, grad);
        if a > 0.001 {
            color = mix(color, vec4(mix(quad.color.rgb, e.gradient_color.rgb, grad), 1.), a);
        }
    }

    return vec4<f32>(color);
}

fn in_underline_band(pixel_y: f32, wave_y: f32, baseline_y: f32, underline_thickness: f32) -> bool {
    let y = pixel_y + wave_y;
    return y >= baseline_y && y <= baseline_y + underline_thickness;
}

fn in_strike_band(pixel_y: f32, wave_y: f32, midline_y: f32, strike_thickness: f32) -> bool {
    let y = pixel_y + wave_y;
    return y >= midline_y - strike_thickness * 0.5 && y <= midline_y + strike_thickness * 0.5;
}
