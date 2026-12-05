use std::sync::LazyLock;
mod sdf_renderer;

use al_math::sdf::parse_shader;
pub use sdf_renderer::SdfRenderer;

pub const SDF_SHADER_SOURCE: &str = include_str!("sdf.wgsl");

pub fn sdf_shader() -> &'static str {
    static SOURCE: LazyLock<String> = LazyLock::new(|| {
        parse_shader(
            SDF_SHADER_SOURCE,
            "// ----- Meta Start -----",
            "// ----- Meta End -----",
        )
    });
    &SOURCE
}
