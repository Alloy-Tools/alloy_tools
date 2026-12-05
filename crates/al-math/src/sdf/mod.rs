mod prim_2d;
mod sdf_2d;

pub use prim_2d::{Sdf2dPrim, SDF_PRIM_SIZE};
pub use sdf_2d::{
    arc_sdf_2d, blobby_cross_sdf_2d, capsule_endpoints_sdf_2d, capsule_sdf_2d, chamfer_rect_sdf_2d,
    circle_cross_sdf_2d, circle_sdf_2d, circle_wave_sdf_2d, cross_sdf_2d, cut_disk_sdf_2d,
    egg_sdf_2d, ellipse_sdf_2d, equ_triangle_sdf_2d, heart_sdf_2d, hexagon_sdf_2d, hexagram_sdf_2d,
    horseshoe_sdf_2d, hyperbola_sdf_2d, iso_triangle_sdf_2d, moon_sdf_2d, octogon_sdf_2d,
    parabola_sdf_2d, parabola_segment_sdf_2d, parallelogram_sdf_2d, pentagon_sdf_2d,
    pentagram_sdf_2d, pie_sdf_2d, quadratic_bezier_sdf_2d, quadratic_circle_sdf_2d, rect_sdf_2d,
    rhombus_sdf_2d, ring_sdf_2d, rounded_rect_sdf_2d, rounded_x_sdf_2d, stairs_sdf_2d, star_sdf_2d,
    trapezoid_sdf_2d, triangle_sdf_2d, tunnel_sdf_2d, uneven_capsule_sdf_2d, vesica_sdf_2d, Sdf2d,
    Sdf2dBoolean, Sdf2dGroup, Sdf2dKind, Sdf2dOp, SDF_GROUP_SIZE, SDF_OP_SIZE,
};

pub const SDF_HEADER: &str = include_str!("sdf_functions.wgsl");

pub fn strip_editor_meta(source: &str, meta_start: &str, meta_end: &str) -> String {
    // Find the start of the editor meta block.
    let start_pos = match source.find(meta_start) {
        Some(pos) => pos,
        None => {
            // No Start marker: fall back to stripping everything above Meta End.
            match source.find(meta_end) {
                Some(pos) => {
                    let rest = &source[pos + meta_end.len()..];
                    return rest
                        .strip_prefix("\r\n")
                        .or_else(|| rest.strip_prefix('\n'))
                        .unwrap_or(rest)
                        .to_string();
                }
                None => return source.to_string(),
            }
        }
    };

    // Find the end of the editor meta block.
    let end_search = &source[start_pos..];
    let end_pos = match end_search.find(meta_end) {
        Some(pos) => start_pos + pos + meta_end.len(),
        None => source.len(),
    };

    // Keep everything before Meta Start, skip to after Meta End.
    let before = &source[..start_pos];
    let after = &source[end_pos..];
    let after = after
        .strip_prefix("\r\n")
        .or_else(|| after.strip_prefix('\n'))
        .unwrap_or(after);

    // Join before and after with a newline between them.
    if before.is_empty() {
        after.to_string()
    } else if after.is_empty() {
        before.to_string()
    } else {
        format!("{before}\n{after}")
    }
}

pub fn parse_shader(source: &str, meta_start: &str, meta_end: &str) -> String {
    format!(
        "{}{}",
        SDF_HEADER,
        strip_editor_meta(source, meta_start, meta_end)
    )
}
