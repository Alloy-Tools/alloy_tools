struct Globals {
    resolution: vec2<f32>,
    view_size: f32,
    _pad: f32,
}

@group(0) @binding(0)
var<uniform> globals: Globals;
@group(0) @binding(1)
var<storage, read> sdf: SdfData;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec2<f32>,
    @location(1) color: vec4<f32>,
    @interpolate(flat)
    @location(2) prim_idx: u32,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VsOut {
    let prim = sdf.prims[ii];
    let pad = globals.view_size / globals.resolution.y * 6.;
    let aabb = eval_aabb(prim, pad, globals.view_size);

    // Two triangles spanning [0,1]^2.
    var corners = array<vec2<f32>, 6>(
            vec2<f32>(0.0, 0.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(0.0, 1.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(1.0, 1.0),
            vec2<f32>(0.0, 1.0),
        );
    let c = corners[vi];
    let world = mix(aabb.min, aabb.max, c);
    let aspect = globals.resolution.x / globals.resolution.y;
    let ndc = 2. * world / (globals.view_size * vec2<f32>(aspect, 1.));

    var out: VsOut;
    out.clip = vec4<f32>(ndc, 0., 1.);
    out.world = world;
    out.color = sdf_color(prim);
    out.prim_idx = ii;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    let prim = sdf.prims[in.prim_idx];
    let d = eval_sdf(in.world, prim);

    let aa = max(fwidth(d), 1e-5);
    let stroke_w = aa * 3.5;
    let saa = smoothstep(-aa, aa, d);
    let fill = 1. - saa;
    let stroke = saa * (1. - smoothstep(stroke_w - aa, stroke_w + aa, d));
    let alpha = fill + stroke;
    if alpha <= 0. {
        discard;
    }
    let stroke_color = sdf_stroke_color(prim).rgb;
    let color = sdf_color(prim);
    let col = mix(color.rgb, stroke_color, stroke / max(alpha, 1e-5));

    return vec4<f32>(col, color.a * alpha);
}

// ----- Meta Start -----
struct SdfData {
    count: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
    prims: array<SdfPrim>,
}

struct Aabb {
    min: vec2<f32>,
    max: vec2<f32>,
}

struct SdfPrim {
    a: vec2<f32>,
    b: vec2<f32>,
    c: vec2<f32>,
    radius: f32,
    aux: f32,
    aux_2: u32,
    kind: u32,
    color: u32,
    stroke_color: u32,
    m_inv: vec4<f32>,
}

struct SdfOp {
    round: f32,
    onion: f32,
    elongate: vec2<f32>,
    elongate_origin: vec2<f32>,
    boolean: u32,
    smoothing: f32,
}

struct SdfGroup {
    start: u32,
    len: u32,
}

fn inverse_mat(_prim: SdfPrim) -> mat2x2<f32> {
    return mat2x2<f32>(
            vec2<f32>(1., 0.),
            vec2<f32>(0., 1.),
        );
}

fn sdf_color(_prim: SdfPrim) -> vec4<f32> {
    return vec4<f32>(0.);
}

fn sdf_stroke_color(_prim: SdfPrim) -> vec4<f32> {
    return vec4<f32>(0.);
}

fn shade_sdf(d: f32, color: vec4<f32>, stroke_color: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(1.);
}

fn eval_shape(_local: vec2<f32>, _prim: SdfPrim) -> f32 {
    return 0.;
}

fn eval_sdf(_p: vec2<f32>, _prim: SdfPrim) -> f32 {
    return 0.;
}

fn eval_sdf_ops(_p: vec2<f32>, _prim: SdfPrim, _op: SdfOp) -> f32 {
    return 0.;
}

fn eval_aabb(_prim: SdfPrim, _pad: f32, _view_size: f32) -> Aabb {
    var out: Aabb;
    return out;
}

fn eval_aabb_ops(_prim: SdfPrim, _op: SdfOp, _pad: f32, _view_size: f32) -> Aabb {
    var out: Aabb;
    return out;
}

fn op_union(_a: f32, _b: f32) -> f32 {
    return 0.;
}

fn op_subtraction(_a: f32, _b: f32) -> f32 {
    return 0.;
}

fn op_smooth_union(_a: f32, _b: f32, _k: f32) -> f32 {
    return 0.;
}

fn op_smooth_subtraction(_a: f32, _b: f32, _k: f32) -> f32 {
    return 0.;
}
// ----- Meta End -----
