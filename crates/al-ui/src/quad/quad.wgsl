struct Globals {
    resolution: vec2<f32>,
    view_size: f32,
    _pad: f32,
}

struct UiQuad {
    min: vec2<f32>,
    max: vec2<f32>,
    color: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> globals: Globals;
@group(0) @binding(1)
var<storage, read> quads: array<UiQuad>;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_quad(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VsOut {
    let quad = quads[ii];
    var corners = array<vec2<f32>, 6>(
            vec2<f32>(0.0, 0.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(0.0, 1.0),
            vec2<f32>(1.0, 0.0),
            vec2<f32>(1.0, 1.0),
            vec2<f32>(0.0, 1.0),
        );
    let c = corners[vi];
    let pos = mix(quad.min, quad.max, c);
    var out: VsOut;
    out.clip = vec4<f32>(pos.x, -pos.y, 0.0, 1.0);
    out.color = quad.color;
    return out;
}

@fragment
fn fs_quad(in: VsOut) -> @location(0) vec4<f32> {
    return in.color;
}
