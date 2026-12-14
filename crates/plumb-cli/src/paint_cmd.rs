//! Headless batch PBR baking, material application, and ORM/Unity packing for `plumb-cli paint`.

use std::path::Path;

use geo_kernel::io::write_bytes_atomic;
use geo_kernel::{Mesh, PaintTexture};
use image::{Rgba, RgbaImage};

/// Options parsed for `plumb-cli paint`.
pub struct PaintBatchOptions {
    pub input: String,
    pub material: String,
    pub size: usize,
    pub bake: bool,
    pub out_dir: String,
}

/// Executes headless batch texturing for `mesh` and writes PBR maps + `.glb` into `opts.out_dir`.
pub fn run_paint_batch(mesh: &Mesh, opts: &PaintBatchOptions) -> Result<(), String> {
    let out_dir = Path::new(&opts.out_dir);
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Create out dir failed: {e}"))?;

    let stem = Path::new(&opts.input)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("prop");
    let size = opts.size.clamp(64, 4096);

    let (base_col, rough_val, metal_val, grain_amp) = resolve_material_params(&opts.material);

    let mut albedo = PaintTexture::new(size, size, [0, 0, 0, 255]);
    let mut roughness = PaintTexture::new(size, size, [0, 0, 0, 255]);
    let mut metallic = PaintTexture::new(size, size, [0, 0, 0, 255]);
    let mut height = PaintTexture::new(size, size, [128, 128, 128, 255]);

    let pmat_layers = load_pmat_layers(&opts.material);
    if !pmat_layers.is_empty() {
        for (l_idx, layer) in pmat_layers.iter().enumerate() {
            let op = layer.opacity.clamp(0.0, 1.0);
            for y in 0..size {
                let v = y as f32 / size as f32;
                for x in 0..size {
                    let u = x as f32 / size as f32;
                    let idx = y * size + x;
                    let mask_w = if l_idx == 0 {
                        1.0
                    } else {
                        let edge = u.min(1.0 - u).min(v).min(1.0 - v);
                        ((1.0 - edge * 8.0).clamp(0.0, 1.0) * op).clamp(0.0, 1.0)
                    };
                    let inv = 1.0 - mask_w;
                    albedo.data[idx] = [
                        (albedo.data[idx][0] as f32 * inv + layer.base_rgba[0] as f32 * mask_w) as u8,
                        (albedo.data[idx][1] as f32 * inv + layer.base_rgba[1] as f32 * mask_w) as u8,
                        (albedo.data[idx][2] as f32 * inv + layer.base_rgba[2] as f32 * mask_w) as u8,
                        255,
                    ];
                    let rb = (roughness.data[idx][0] as f32 * inv + layer.roughness as f32 * mask_w) as u8;
                    roughness.data[idx] = [rb, rb, rb, 255];
                    let mb = (metallic.data[idx][0] as f32 * inv + layer.metallic as f32 * mask_w) as u8;
                    metallic.data[idx] = [mb, mb, mb, 255];
                }
            }
        }
    } else {
        for y in 0..size {
            let v = y as f32 / size as f32;
            for x in 0..size {
                let u = x as f32 / size as f32;
                let n = value_noise(u * 12.0, v * 12.0) * 0.65 + value_noise(u * 32.0, v * 32.0) * 0.35;
                let mod_f = 1.0 + (n - 0.5) * grain_amp;
                let idx = y * size + x;
                albedo.data[idx] = [
                    (base_col[0] as f32 * mod_f).clamp(0.0, 255.0) as u8,
                    (base_col[1] as f32 * mod_f).clamp(0.0, 255.0) as u8,
                    (base_col[2] as f32 * mod_f).clamp(0.0, 255.0) as u8,
                    255,
                ];
                let r = (rough_val as f32 + (n - 0.5) * 42.0).clamp(15.0, 250.0) as u8;
                roughness.data[idx] = [r, r, r, 255];
                metallic.data[idx] = [metal_val, metal_val, metal_val, 255];
                let h = (128.0 + (n - 0.5) * 180.0).clamp(0.0, 255.0) as u8;
                height.data[idx] = [h, h, h, 255];
            }
        }
    }

    let ao = if opts.bake {
        let baked_ao = bake_simple_ao(mesh, size);
        save_png(&baked_ao, &out_dir.join(format!("{stem}_ao.png")))?;
        Some(baked_ao)
    } else {
        None
    };

    let normal = generate_sobel_normal(&height, 2.0);
    let orm = pack_orm(ao.as_ref(), &roughness, &metallic);
    let maskmap = pack_unity_maskmap(ao.as_ref(), &roughness, &metallic);

    save_png(&albedo, &out_dir.join(format!("{stem}_albedo.png")))?;
    save_png(&roughness, &out_dir.join(format!("{stem}_roughness.png")))?;
    save_png(&metallic, &out_dir.join(format!("{stem}_metallic.png")))?;
    save_png(&normal, &out_dir.join(format!("{stem}_normal.png")))?;
    save_png(&orm, &out_dir.join(format!("{stem}_orm.png")))?;
    save_png(
        &maskmap,
        &out_dir.join(format!("{stem}_unity_maskmap.png")),
    )?;

    let glb_path = out_dir.join(format!("{stem}_painted.glb"));
    write_bytes_atomic(&glb_path, &mesh.to_glb(stem))
        .map_err(|e| format!("GLB export failed: {e}"))?;

    println!(
        "PASS: painted {stem} ({size}x{size}, bake={}) -> {}",
        opts.bake,
        out_dir.display()
    );
    Ok(())
}

struct PmatLayerSpec {
    base_rgba: [u8; 3],
    roughness: u8,
    metallic: u8,
    opacity: f32,
}

fn load_pmat_layers(spec: &str) -> Vec<PmatLayerSpec> {
    let p = Path::new(spec);
    if !p.exists() {
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(p) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    let Some(arr) = val.get("layers").and_then(|l| l.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .map(|item| {
            let col = item
                .get("base_rgba")
                .and_then(|c| c.as_array())
                .filter(|c| c.len() >= 3)
                .map_or([140, 110, 80], |c| {
                    [
                        c[0].as_u64().unwrap_or(140) as u8,
                        c[1].as_u64().unwrap_or(110) as u8,
                        c[2].as_u64().unwrap_or(80) as u8,
                    ]
                });
            PmatLayerSpec {
                base_rgba: col,
                roughness: item.get("roughness").and_then(|v| v.as_u64()).unwrap_or(178) as u8,
                metallic: item.get("metallic").and_then(|v| v.as_u64()).unwrap_or(0) as u8,
                opacity: item.get("opacity").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
            }
        })
        .collect()
}

fn resolve_material_params(spec: &str) -> ([u8; 3], u8, u8, f32) {
    let p = Path::new(spec);
    if p.exists() {
        if let Ok(text) = std::fs::read_to_string(p) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(first) = val.get("layers").and_then(|l| l.as_array()).and_then(|a| a.first()) {
                    let col = first
                        .get("base_rgba")
                        .and_then(|c| c.as_array())
                        .filter(|c| c.len() >= 3)
                        .map_or([140, 110, 80], |c| {
                            [
                                c[0].as_u64().unwrap_or(140) as u8,
                                c[1].as_u64().unwrap_or(110) as u8,
                                c[2].as_u64().unwrap_or(80) as u8,
                            ]
                        });
                    let rough = first.get("roughness").and_then(|v| v.as_u64()).unwrap_or(178) as u8;
                    let metal = first.get("metallic").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
                    return (col, rough, metal, 0.30);
                }
            }
        }
    }
    let lower = spec.to_ascii_lowercase();
    if lower.contains("iron") || lower.contains("steel") || lower.contains("metal") {
        ([115, 118, 126], 92, 235, 0.28)
    } else if lower.contains("gold") || lower.contains("brass") {
        ([218, 174, 72], 68, 245, 0.22)
    } else if lower.contains("stone") || lower.contains("rock") {
        ([138, 134, 126], 215, 0, 0.36)
    } else if lower.contains("moss") {
        ([78, 110, 52], 228, 0, 0.42)
    } else if lower.contains("plaster") {
        ([212, 204, 188], 208, 0, 0.18)
    } else {
        // Default warm oak / barrel wood
        ([134, 88, 52], 188, 0, 0.34)
    }
}

fn bake_simple_ao(mesh: &Mesh, size: usize) -> PaintTexture {
    let mut ao = PaintTexture::new(size, size, [235, 235, 235, 255]);
    if mesh.vertex_count() == 0 {
        return ao;
    }
    let avg_valence = (mesh.edge_count() as f32 * 2.0 / mesh.vertex_count() as f32).clamp(2.0, 12.0);
    let base_ao = (255.0 - (avg_valence - 3.0) * 14.0).clamp(145.0, 250.0) as u8;
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let border = u.min(1.0 - u).min(v).min(1.0 - v);
            let edge_shade = (border * 18.0).clamp(0.75, 1.0);
            let val = (base_ao as f32 * edge_shade) as u8;
            ao.data[y * size + x] = [val, val, val, 255];
        }
    }
    ao
}

fn generate_sobel_normal(height: &PaintTexture, strength: f32) -> PaintTexture {
    let w = height.width;
    let h = height.height;
    let mut out = PaintTexture::new(w, h, [128, 128, 255, 255]);
    for y in 0..h {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for x in 0..w {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            let sample = |sx: usize, sy: usize| height.get_pixel(sx, sy)[0] as f32 / 255.0;
            let dx = (sample(xp, ym) + 2.0 * sample(xp, y) + sample(xp, yp))
                - (sample(xm, ym) + 2.0 * sample(xm, y) + sample(xm, yp));
            let dy = (sample(xm, yp) + 2.0 * sample(x, yp) + sample(xp, yp))
                - (sample(xm, ym) + 2.0 * sample(x, ym) + sample(xp, ym));
            let nx = -dx * strength;
            let ny = -dy * strength;
            let nz = 1.0_f32;
            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            out.data[y * w + x] = [
                (((nx / len) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
                (((ny / len) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
                (((nz / len) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
                255,
            ];
        }
    }
    out
}

fn pack_orm(
    ao: Option<&PaintTexture>,
    roughness: &PaintTexture,
    metallic: &PaintTexture,
) -> PaintTexture {
    let mut out = PaintTexture::new(roughness.width, roughness.height, [255, 178, 0, 255]);
    for i in 0..out.data.len() {
        let ao_b = ao.map_or(255, |t| t.data[i][0]);
        out.data[i] = [ao_b, roughness.data[i][0], metallic.data[i][0], 255];
    }
    out
}

fn pack_unity_maskmap(
    ao: Option<&PaintTexture>,
    roughness: &PaintTexture,
    metallic: &PaintTexture,
) -> PaintTexture {
    let mut out = PaintTexture::new(roughness.width, roughness.height, [0, 255, 0, 77]);
    for i in 0..out.data.len() {
        let ao_b = ao.map_or(255, |t| t.data[i][0]);
        let smooth = 255u8.saturating_sub(roughness.data[i][0]);
        out.data[i] = [metallic.data[i][0], ao_b, 0, smooth];
    }
    out
}

fn save_png(tex: &PaintTexture, path: &Path) -> Result<(), String> {
    let mut img = RgbaImage::new(tex.width as u32, tex.height as u32);
    for (i, px) in tex.data.iter().enumerate() {
        let x = (i % tex.width) as u32;
        let y = (i / tex.width) as u32;
        img.put_pixel(x, y, Rgba(*px));
    }
    img.save(path)
        .map_err(|e| format!("Save {} failed: {e}", path.display()))
}

fn value_noise(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let fx = x - xi as f32;
    let fy = y - yi as f32;
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);
    let h = |ix: i32, iy: i32| -> f32 {
        let mut n = (ix.wrapping_mul(374_761_393)) ^ (iy.wrapping_mul(668_265_263));
        n = n.wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) as u32 as f32) / u32::MAX as f32
    };
    let a = h(xi, yi);
    let b = h(xi + 1, yi);
    let c = h(xi, yi + 1);
    let d = h(xi + 1, yi + 1);
    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_run_paint_batch_should_emit_pbr_maps_and_glb() {
        let cube = create_cube(1.0);
        let dir = std::env::temp_dir().join("plumb_cli_paint_test");
        let _ = std::fs::remove_dir_all(&dir);
        let opts = PaintBatchOptions {
            input: "crate_prop.glb".to_string(),
            material: "oak".to_string(),
            size: 64,
            bake: true,
            out_dir: dir.to_string_lossy().into_owned(),
        };
        let res = run_paint_batch(&cube, &opts);
        assert!(res.is_ok());
        assert!(dir.join("crate_prop_albedo.png").exists());
        assert!(dir.join("crate_prop_orm.png").exists());
        assert!(dir.join("crate_prop_unity_maskmap.png").exists());
        assert!(dir.join("crate_prop_ao.png").exists());
        assert!(dir.join("crate_prop_painted.glb").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
