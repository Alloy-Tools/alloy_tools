pub mod atlas_generator;
pub mod atlas_state;
pub mod common;
pub mod text_renderer;

pub use text_renderer::TextRenderer;

pub const MTSDF_TEXT_SHADER: &str = include_str!("mtsdf_text.wgsl");
