//! MTSDF (Multi-channel Signed Distance Field) atlas generator.
//!
//! Uses `klyff_msdf` with the `wgpu` feature for GPU-accelerated atlas generation.
//! Generates MTSDF atlases from TTF font files where the SDF is stored in the alpha channel.

use super::common::{
    FontAtlas, FontEntry, FontError, FontMetrics, FontSpec, GlyphInfo, TextGlobals,
};
use image::RgbaImage;
use klyff_msdf::{
    skrifa::{
        instance::{LocationRef, Size},
        FontRef, GlyphId, MetadataProvider,
    },
    GpuAtlasRegion, MsdfGenerator, MtsdfGpuWriter, SkrifaOutlineProvider,
};
use std::{collections::HashMap, path::Path};

/// A simple first-fit packer for the atlas.
pub struct SimplePacker {
    atlas_width: u32,
    atlas_height: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    padding: u32,
    pub peak_y: u32,
}

impl SimplePacker {
    pub fn new(width: u32, height: u32, padding: u32) -> Self {
        Self {
            atlas_width: width,
            atlas_height: height,
            cursor_x: padding,
            cursor_y: padding,
            row_height: 0,
            padding,
            peak_y: 0,
        }
    }

    /// Returns (x, y) of the top-left of the allocated cell, including padding.
    /// The content rect is (x+padding, y+padding, w-2p, h-2p).
    pub fn allocate(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if self.cursor_x + w + self.padding > self.atlas_width {
            self.cursor_x = self.padding;
            self.cursor_y += self.row_height + self.padding;
            self.row_height = 0;
        }
        if self.cursor_y + h + self.padding > self.atlas_height {
            return None;
        }
        let pos = (self.cursor_x, self.cursor_y);
        self.cursor_x += w + self.padding;
        self.row_height = self.row_height.max(h);
        self.peak_y = self.peak_y.max(self.cursor_y + h);
        Some(pos)
    }
}

/// Configuration for atlas generation.
#[derive(Debug, Clone, Copy)]
pub struct AtlasGenConfig {
    pub atlas_size: u32,
    ///REQUIREMENT: padding ≥ max(OUTLINE_WIDTH, GLOW_WIDTH)
    pub padding: u32,
}

impl Default for AtlasGenConfig {
    fn default() -> Self {
        Self {
            atlas_size: 1024,
            padding: 12,
        }
    }
}

/// Build an MTSDF atlas from font files using the GPU.
pub fn build_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    config: AtlasGenConfig,
    font_specs: Vec<FontSpec>,
    quads_buffer: &wgpu::Buffer,
    effects_buffer: &wgpu::Buffer,
    ui_globals_buffer: &wgpu::Buffer,
    text_bgl: &wgpu::BindGroupLayout,
) -> Result<FontAtlas, FontError> {
    let atlas_size = config.atlas_size;
    let padding = config.padding;
    let mut fonts = Vec::new();
    let mut atlas_full = false;

    // Create the atlas texture (linear, not sRGB - raw distance data).
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("MTSDF Atlas"),
        size: wgpu::Extent3d {
            width: atlas_size,
            height: atlas_size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let mut packer = SimplePacker::new(atlas_size, atlas_size, padding);
    let mut names = Vec::new();

    let mut generator = MsdfGenerator::new();
    let mut writer = MtsdfGpuWriter::new(device);

    for spec in font_specs {
        if atlas_full {
            break;
        }
        let path = spec.path();
        let name = spec.name().to_owned();
        let em_size = spec.em_size();
        if names.contains(&name) {
            return Err(FontError::DuplicateName(name));
        }
        let font_data = match std::fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Failed to read font {} at {:?}: {}", &name, path, e);
                continue;
            }
        };
        let font = match FontRef::from_index(&font_data, 0) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Failed to parse font {} at {:?}: {}", &name, path, e);
                continue;
            }
        };
        let font_metrics = font.metrics(Size::new(em_size), LocationRef::default());
        let font_glyph_metrics = font.glyph_metrics(Size::new(em_size), LocationRef::default());

        // Pre-compute all metrics
        let mut glyph_data: Vec<(
            char,
            GlyphId,
            f32,
            klyff_msdf::skrifa::raw::types::BoundingBox<f32>,
        )> = Vec::new();
        for &ch in spec.charset() {
            let glyph_id = match font.charmap().map(ch) {
                Some(g) if g.to_u32() != 0 => g,
                _ => continue,
            };
            let advance = font_glyph_metrics.advance_width(glyph_id).unwrap_or(0.0);
            let bbox = font_glyph_metrics.bounds(glyph_id).unwrap_or_default();
            glyph_data.push((ch, glyph_id, advance, bbox));
        }

        let mut glyphs = HashMap::new();
        // Read outlines and build regions
        for (codepoint, glyph_id, advance, bbox) in glyph_data {
            let outline =
                match generator.read_glyph(&SkrifaOutlineProvider::new(font.clone(), glyph_id)) {
                    Ok(o) => o,
                    Err(_) => {
                        // Empty-outline glyph
                        glyphs.insert(
                            codepoint,
                            GlyphInfo {
                                uv_min: [0.0, 0.0],
                                uv_max: [0.0, 0.0],
                                quad_size: [0.0, 0.0],
                                bearing: [0.0, 0.0],
                                advance,
                            },
                        );
                        continue;
                    }
                };

            let cell_w = ((bbox.x_max - bbox.x_min).ceil() as u32).max(1) + 2 * padding;
            let cell_h = ((bbox.y_max - bbox.y_min).ceil() as u32).max(1) + 2 * padding;

            let (x, y) = match packer.allocate(cell_w, cell_h) {
                Some(p) => p,
                None => {
                    eprintln!(
                        "Atlas full ({}px). Increase size or trim charset.",
                        atlas_size
                    );
                    atlas_full = true;
                    break;
                }
            };

            let region = GpuAtlasRegion {
                layer: 0,
                min_x: x,
                min_y: y,
                width: cell_w,
                height: cell_h,
                padding_x: padding,
                padding_y: padding,
            };

            writer.add_glyph(outline, region);

            glyphs.insert(
                codepoint,
                GlyphInfo {
                    uv_min: [x as f32 / atlas_size as f32, y as f32 / atlas_size as f32],
                    uv_max: [
                        (x + cell_w) as f32 / atlas_size as f32,
                        (y + cell_h) as f32 / atlas_size as f32,
                    ],
                    quad_size: [cell_w as f32, cell_h as f32],
                    bearing: [bbox.x_min - padding as f32, -bbox.y_max - padding as f32],
                    advance,
                },
            );
        }
        if atlas_full {
            break;
        }

        let ascent_n = font_metrics.ascent / em_size;
        let cap_height_n = font_metrics
            .cap_height
            .map(|n| n / em_size)
            .unwrap_or(ascent_n * 0.7);
        let (underline_offset_n, underline_size_n) = font_metrics
            .underline
            .map(|und| (-und.offset / em_size, und.thickness / em_size))
            .unwrap_or((-0.075, 0.05));
        let (strikethrough_offset_n, strikethrough_size_n) = font_metrics
            .strikeout
            .map(|stk| (-stk.offset / em_size, stk.thickness / em_size))
            .unwrap_or((-cap_height_n * 0.5, 0.05));
        fonts.push(FontEntry::new(
            spec,
            FontMetrics::new(
                em_size,
                ascent_n,
                font_metrics.descent.abs() / em_size,
                font_metrics.leading.abs() / em_size,
                cap_height_n,
                font_metrics
                    .x_height
                    .map(|n| n / em_size)
                    .unwrap_or(cap_height_n * 0.7),
                underline_offset_n,
                underline_size_n,
                strikethrough_offset_n,
                strikethrough_size_n,
            ),
            glyphs,
        ));
        names.push(name);
    }
    if atlas_full {
        //TODO: Fill actual missing chars
        return Err(FontError::AtlasFull {
            missing: Vec::new(),
        });
    }

    // One flush: all glyphs generated in a single GPU pass-set.
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    writer.write_glyphs(device, queue, &mut encoder, &texture);
    queue.submit(std::iter::once(encoder.finish()));

    /*eprintln!(
        "Atlas used {} / {} px vertically",
        packer.peak_y, atlas_size
    );*/

    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("MTSDF Atlas Sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        ..Default::default()
    });

    let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Text Globals Buffer"),
        size: std::mem::size_of::<TextGlobals>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    //TODO: split out time?
    queue.write_buffer(
        &globals_buffer,
        0,
        bytemuck::bytes_of(&TextGlobals::new(
            [atlas_size as f32, atlas_size as f32],
            0.5,
            0.,
        )),
    );

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Text Bind Group"),
        layout: text_bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: quads_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: globals_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: effects_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: ui_globals_buffer.as_entire_binding(),
            },
        ],
    });

    Ok(FontAtlas::new(
        atlas_size,
        texture,
        view,
        sampler,
        fonts,
        globals_buffer,
        bind_group,
    ))
}

/// Read a wgpu texture back to CPU as an `RgbaImage`.
pub fn read_texture_to_image(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Option<RgbaImage> {
    let unpadded_bpr = 4 * width;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT; // 256
    let padded_bpr = unpadded_bpr.div_ceil(align) * align;

    // Create a readback buffer.
    let buffer_size = (padded_bpr as u64) * (height as u64);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Atlas Readback"),
        size: buffer_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bpr),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));

    // Map and wait.
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });

    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    // Surface any error
    rx.recv().ok()?.ok()?;

    // Copy data out
    let data = slice.get_mapped_range().ok()?;
    let mut image = RgbaImage::new(width, height);
    let row_bytes = unpadded_bpr as usize;
    let stride = padded_bpr as usize;
    for y in 0..height as usize {
        let src = &data[y * stride..y * stride + row_bytes];
        let dst_start = y * row_bytes;
        image.as_mut()[dst_start..dst_start + row_bytes].copy_from_slice(src);
    }
    drop(data);
    readback.unmap();

    Some(image)
}

/// Save the rendered atlas texture as a PNG file for debugging.
pub fn save_atlas_png(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
    output_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    read_texture_to_image(device, queue, texture, width, height)
        .ok_or("Failed to read atlas texture from GPU")?
        .save_with_format(output_path, image::ImageFormat::Png)?;
    Ok(())
}

/// A single rendered glyph instance.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GlyphInstance {
    pub pos_px: [f32; 2],
    pub size_px: [f32; 2],
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packer_basic() {
        let mut packer = SimplePacker::new(100, 100, 2);
        assert_eq!(packer.allocate(10, 10), Some((2, 2)));
        assert_eq!(packer.allocate(20, 15), Some((14, 2)));
        assert!(packer.peak_y > 0);
    }

    #[test]
    fn test_packer_wrap() {
        let mut packer = SimplePacker::new(50, 100, 2);
        assert_eq!(packer.allocate(30, 20), Some((2, 2)));
        assert_eq!(packer.allocate(30, 20), Some((2, 24)));
    }
}
