//! Native full-resolution UDIM `Texture2dArray` storage & WGSL tile-indexing helpers.

/// WGSL helper snippet for sampling a full-res `texture_2d_array` indexed by UDIM `floor(uv)`.
pub const UDIM_TILE_SAMPLE_WGSL: &str = r#"
fn sample_udim_tile(
    udim_array: texture_2d_array<f32>,
    samp: sampler,
    uv: vec2<f32>,
    max_tiles: u32,
) -> vec4<f32> {
    let tile_u = u32(max(floor(uv.x), 0.0));
    let tile_v = u32(max(floor(uv.y), 0.0));
    let idx = min(tile_u + tile_v * 10u, max(max_tiles, 1u) - 1u);
    return textureSample(udim_array, samp, fract(uv), i32(idx));
}
"#;

/// Persistent GPU `Texture2dArray` holding full-resolution UDIM tiles (`1001`, `1002`, ...).
pub struct GpuUdimTextureArray {
    tex: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub dims: [u32; 2],
    pub max_tiles: u32,
}

impl GpuUdimTextureArray {
    /// Allocates a full-res `width x height x max_tiles` `D2Array` texture for UDIM rendering.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32, max_tiles: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let tiles = max_tiles.clamp(1, 16);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Plumb Painter UDIM Texture2dArray"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: tiles,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Self {
            tex,
            view,
            dims: [w, h],
            max_tiles: tiles,
        }
    }

    /// Uploads full-resolution RGBA8 pixels into UDIM tile slot `slot_index` (`0` = `1001`, ...).
    pub fn upload_tile(&self, queue: &wgpu::Queue, slot_index: u32, rgba: &[u8]) {
        let [w, h] = self.dims;
        if slot_index >= self.max_tiles || rgba.len() != (w * h * 4) as usize {
            return;
        }
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.tex,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: slot_index,
                },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_udim_wgsl_should_contain_tile_sampler() {
        assert!(UDIM_TILE_SAMPLE_WGSL.contains("sample_udim_tile"));
        assert!(UDIM_TILE_SAMPLE_WGSL.contains("texture_2d_array"));
    }
}
