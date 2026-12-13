//! PBR texture map export (PNG / EXR) and embedded-texture GLB export.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use geo_kernel::io::glb_scene::GlbMaterialSpec;
use geo_kernel::{Mesh, PaintTexture};
use image::{ImageFormat, RgbaImage};

use crate::layer_stack::{CompositePbrMaps, LayerStack};
use crate::mesh_maps::BakedMeshMaps;

/// Output image format and bit depth for PBR map export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapExportFormat {
    Png,
    Png16,
    Exr,
}

impl MapExportFormat {
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png | Self::Png16 => "png",
            Self::Exr => "exr",
        }
    }
}

/// Converts a grayscale height canvas into a tangent-space normal map using Sobel gradients.
#[must_use]
pub fn generate_normal_map_from_height(height: &PaintTexture, strength: f32) -> PaintTexture {
    let w = height.width;
    let h = height.height;
    if w == 0 || h == 0 {
        return PaintTexture::new(1, 1, [128, 128, 255, 255]);
    }
    let mut out = PaintTexture::new(w, h, [128, 128, 255, 255]);
    let s = strength.max(0.01);

    let sample = |x: isize, y: isize| -> f32 {
        let sx = x.rem_euclid(w as isize) as usize;
        let sy = y.rem_euclid(h as isize) as usize;
        height.get_pixel(sx, sy)[0] as f32 / 255.0
    };

    for y in 0..h as isize {
        for x in 0..w as isize {
            let tl = sample(x - 1, y - 1);
            let tc = sample(x, y - 1);
            let tr = sample(x + 1, y - 1);
            let ml = sample(x - 1, y);
            let mr = sample(x + 1, y);
            let bl = sample(x - 1, y + 1);
            let bc = sample(x, y + 1);
            let br = sample(x + 1, y + 1);

            let dx = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
            let dy = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);
            let mut nx = -dx * s;
            let mut ny = -dy * s;
            let mut nz = 1.0_f32;
            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            nx /= len;
            ny /= len;
            nz /= len;

            out.set_pixel(
                x as usize,
                y as usize,
                [
                    ((nx * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((ny * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((nz * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    255,
                ],
            );
        }
    }
    out
}

/// Encodes a [`PaintTexture`] to in-memory PNG bytes for GLB embedding.
pub fn encode_texture_to_png_bytes(tex: &PaintTexture) -> Result<Vec<u8>, String> {
    let img = paint_texture_to_rgba_image(tex)?;
    let mut cursor = Cursor::new(Vec::new());
    img.write_to(&mut cursor, ImageFormat::Png)
        .map_err(|err| format!("Failed to encode PNG bytes: {err}"))?;
    Ok(cursor.into_inner())
}

/// Saves all composited PBR maps (`albedo`, `roughness`, `metallic`, `height`, `normal`)
/// plus `orm` (`R=AO, G=Roughness, B=Metallic`) when `baked` maps are available.
pub fn export_pbr_maps(
    stack: &LayerStack,
    baked: Option<&BakedMeshMaps>,
    dir: &Path,
    stem: &str,
    format: MapExportFormat,
    normal_strength: f32,
) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(dir)
        .map_err(|err| format!("Failed to create output directory {}: {err}", dir.display()))?;
    let maps = stack.composite_all();
    let normal = generate_normal_map_from_height(&maps.height, normal_strength);
    let ext = format.extension();

    let entries = [
        ("albedo", &maps.albedo),
        ("roughness", &maps.roughness),
        ("metallic", &maps.metallic),
        ("height", &maps.height),
        ("normal", &normal),
    ];

    let mut written = Vec::with_capacity(entries.len() + 1);
    for (suffix, tex) in entries {
        let path = dir.join(format!("{stem}_{suffix}.{ext}"));
        save_paint_texture(tex, &path, format)?;
        written.push(path);
    }

    let orm = pack_orm_texture(baked.map(|b| &b.ao), &maps.roughness, &maps.metallic);
    let orm_path = dir.join(format!("{stem}_orm.{ext}"));
    save_paint_texture(&orm, &orm_path, format)?;
    written.push(orm_path);

    let mask_map = pack_unity_mask_map(baked.map(|b| &b.ao), &maps.roughness, &maps.metallic);
    let mask_path = dir.join(format!("{stem}_unity_maskmap.{ext}"));
    save_paint_texture(&mask_map, &mask_path, format)?;
    written.push(mask_path);
    Ok(written)
}

/// Packs Unity HDRP/URP MaskMap (`R=Metallic, G=AO, B=0, A=Smoothness`).
#[must_use]
pub fn pack_unity_mask_map(
    ao: Option<&PaintTexture>,
    roughness: &PaintTexture,
    metallic: &PaintTexture,
) -> PaintTexture {
    let w = roughness.width.min(metallic.width);
    let h = roughness.height.min(metallic.height);
    let mut out = PaintTexture::new(w, h, [0, 255, 0, 128]);
    for y in 0..h {
        for x in 0..w {
            let ao_b = ao.map_or(255, |a| {
                let ax = (x * a.width / w.max(1)).min(a.width.saturating_sub(1));
                let ay = (y * a.height / h.max(1)).min(a.height.saturating_sub(1));
                a.get_pixel(ax, ay)[0]
            });
            let idx = y * w + x;
            let smoothness = 255 - roughness.data[idx][0];
            out.data[idx] = [metallic.data[idx][0], ao_b, 0, smoothness];
        }
    }
    out
}

/// Packs `R = AO`, `G = Roughness`, `B = Metallic` into an engine-ready ORM texture.
#[must_use]
pub fn pack_orm_texture(
    ao: Option<&PaintTexture>,
    roughness: &PaintTexture,
    metallic: &PaintTexture,
) -> PaintTexture {
    let w = roughness.width.min(metallic.width);
    let h = roughness.height.min(metallic.height);
    let mut out = PaintTexture::new(w, h, [255, 178, 0, 255]);
    for y in 0..h {
        for x in 0..w {
            let ao_b = ao.map_or(255, |a| {
                let ax = (x * a.width / w.max(1)).min(a.width.saturating_sub(1));
                let ay = (y * a.height / h.max(1)).min(a.height.saturating_sub(1));
                a.get_pixel(ax, ay)[0]
            });
            let idx = y * w + x;
            out.data[idx] = [ao_b, roughness.data[idx][0], metallic.data[idx][0], 255];
        }
    }
    out
}

/// Writes the live composited PBR textures to `dir` for GPU viewport binding.
pub fn write_live_pbr_preview_maps(
    stack: &LayerStack,
    baked: Option<&BakedMeshMaps>,
    dir: &Path,
    revision: u64,
    normal_strength: f32,
) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    std::fs::create_dir_all(dir)
        .map_err(|err| format!("Failed to create live cache dir {}: {err}", dir.display()))?;
    let maps = stack.composite_all();
    let normal = generate_normal_map_from_height(&maps.height, normal_strength);
    let orm = pack_orm_texture(baked.map(|b| &b.ao), &maps.roughness, &maps.metallic);

    let albedo_path = dir.join(format!("live_albedo_{revision}.png"));
    let normal_path = dir.join(format!("live_normal_{revision}.png"));
    let orm_path = dir.join(format!("live_orm_{revision}.png"));

    save_paint_texture(&maps.albedo, &albedo_path, MapExportFormat::Png)?;
    save_paint_texture(&normal, &normal_path, MapExportFormat::Png)?;
    save_paint_texture(&orm, &orm_path, MapExportFormat::Png)?;

    Ok((albedo_path, normal_path, orm_path))
}

/// Exports the active mesh as a GLB with the layer stack's painted PBR textures embedded.
pub fn export_glb_with_painted_maps(
    mesh: &Mesh,
    stack: &LayerStack,
    model_name: &str,
    out_path: &Path,
    normal_strength: f32,
) -> Result<(), String> {
    let maps: CompositePbrMaps = stack.composite_all();
    let normal = generate_normal_map_from_height(&maps.height, normal_strength);

    let albedo_png = encode_texture_to_png_bytes(&maps.albedo)?;
    let normal_png = encode_texture_to_png_bytes(&normal)?;
    let mat_name = format!("{model_name}_PaintedMat");

    let avg_roughness = average_channel_f32(&maps.roughness);
    let avg_metallic = average_channel_f32(&maps.metallic);

    let spec = GlbMaterialSpec {
        name: &mat_name,
        base_color_factor: [1.0, 1.0, 1.0, 1.0],
        metallic_factor: avg_metallic,
        roughness_factor: avg_roughness,
        base_color_png: Some(&albedo_png),
        normal_png: Some(&normal_png),
    };

    let bytes = mesh.to_glb_full(model_name, &[spec], &[], &[]);
    std::fs::write(out_path, bytes)
        .map_err(|err| format!("Failed to write GLB {}: {err}", out_path.display()))
}

fn average_channel_f32(tex: &PaintTexture) -> f32 {
    if tex.data.is_empty() {
        return 0.5;
    }
    let sum: f64 = tex.data.iter().map(|px| px[0] as f64 / 255.0).sum();
    (sum / tex.data.len() as f64).clamp(0.0, 1.0) as f32
}

fn paint_texture_to_rgba_image(tex: &PaintTexture) -> Result<RgbaImage, String> {
    RgbaImage::from_raw(tex.width as u32, tex.height as u32, tex.as_rgba8_slice().to_vec())
        .ok_or_else(|| format!("Invalid texture dimensions {}x{}", tex.width, tex.height))
}

/// Exports all UDIM tiles in `tile_set` with Mari-standard `_1001`, `_1002`, ... suffixes.
pub fn export_udim_maps(
    tile_set: &crate::udim_set::UdimTileSet,
    baked: Option<&BakedMeshMaps>,
    dir: &Path,
    stem: &str,
    format: MapExportFormat,
    normal_strength: f32,
) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    for (tile_id, stack) in &tile_set.tiles {
        let tile_stem = format!("{stem}_{}", tile_id.raw());
        let paths = export_pbr_maps(stack, baked, dir, &tile_stem, format, normal_strength)?;
        written.extend(paths);
    }
    Ok(written)
}

fn save_paint_texture(tex: &PaintTexture, path: &Path, format: MapExportFormat) -> Result<(), String> {
    let rgba = paint_texture_to_rgba_image(tex)?;
    match format {
        MapExportFormat::Png => rgba
            .save_with_format(path, ImageFormat::Png)
            .map_err(|err| format!("Failed to save PNG {}: {err}", path.display())),
        MapExportFormat::Png16 => {
            let dyn_img = image::DynamicImage::ImageRgba8(rgba).into_rgba16();
            dyn_img
                .save_with_format(path, ImageFormat::Png)
                .map_err(|err| format!("Failed to save 16-bit PNG {}: {err}", path.display()))
        }
        MapExportFormat::Exr => {
            let dyn_img = image::DynamicImage::ImageRgba8(rgba).into_rgba32f();
            dyn_img
                .save_with_format(path, ImageFormat::OpenExr)
                .map_err(|err| format!("Failed to save EXR {}: {err}", path.display()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_normal_map_when_height_is_flat_should_point_up() {
        let flat = PaintTexture::new(16, 16, [128, 128, 128, 255]);
        let normal = generate_normal_map_from_height(&flat, 2.0);
        let p = normal.get_pixel(8, 8);
        assert!((p[0] as i32 - 128).abs() <= 1);
        assert!((p[1] as i32 - 128).abs() <= 1);
        assert!(p[2] >= 254);
    }

    #[test]
    fn test_export_pbr_maps_when_png_requested_should_write_seven_files_including_orm_and_unity() {
        let stack = LayerStack::new(64, 64);
        let dir = std::env::temp_dir().join("plumb_painter_export_test");
        let _ = std::fs::remove_dir_all(&dir);
        let paths = export_pbr_maps(&stack, None, &dir, "crate", MapExportFormat::Png, 2.0)
            .expect("export should succeed");
        assert_eq!(paths.len(), 7);
        for p in &paths {
            assert!(p.is_file(), "missing {}", p.display());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
