//! Offscreen shaded sphere thumbnails for Material Brush presets and `.pmat` Smart Materials,
//! plus Bent Normal map derivation from baked world normal and AO maps.

use geo_kernel::PaintTexture;

/// Renders a lit PBR sphere thumbnail (`size x size` RGBA8) for previewing a material preset.
#[must_use]
pub fn render_material_sphere_thumbnail(
    base_rgba: [u8; 4],
    roughness_byte: u8,
    metallic_byte: u8,
    size: usize,
) -> Vec<u8> {
    let dim = size.clamp(16, 128);
    let mut pixels = vec![0u8; dim * dim * 4];
    let rough = (roughness_byte as f32 / 255.0).clamp(0.08, 1.0);
    let metal = (metallic_byte as f32 / 255.0).clamp(0.0, 1.0);
    let br = base_rgba[0] as f32 / 255.0;
    let bg = base_rgba[1] as f32 / 255.0;
    let bb = base_rgba[2] as f32 / 255.0;

    // Key light direction normalized
    let lx = 0.52_f32;
    let ly = -0.62_f32;
    let lz = 0.59_f32;
    let shininess = 4.0 + (1.0 - rough) * (1.0 - rough) * 96.0;

    for y in 0..dim {
        let ny = (y as f32 + 0.5) / dim as f32 * 2.0 - 1.0;
        for x in 0..dim {
            let nx = (x as f32 + 0.5) / dim as f32 * 2.0 - 1.0;
            let r2 = nx * nx + ny * ny;
            let idx = (y * dim + x) * 4;
            if r2 > 0.92 {
                continue;
            }
            let nz = (0.92 - r2).max(0.0).sqrt();
            let inv_l = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            let snx = nx * inv_l;
            let sny = ny * inv_l;
            let snz = nz * inv_l;

            let ndl = (snx * lx + sny * ly + snz * lz).max(0.0);
            // Blinn-Phong half vector with view = (0, 0, 1)
            let hx = lx;
            let hy = ly;
            let hz = lz + 1.0;
            let h_inv = 1.0 / (hx * hx + hy * hy + hz * hz).sqrt().max(1e-6);
            let ndh = (snx * hx * h_inv + sny * hy * h_inv + snz * hz * h_inv).max(0.0);
            let spec = ndh.powf(shininess) * (0.25 + 0.75 * (1.0 - rough));

            let ambient = 0.18_f32;
            let diff_w = (ambient + ndl * 0.85) * (1.0 - metal * 0.65);
            let spec_r = (1.0 - metal) + br * metal;
            let spec_g = (1.0 - metal) + bg * metal;
            let spec_b = (1.0 - metal) + bb * metal;

            let fr = (br * diff_w + spec_r * spec).clamp(0.0, 1.0);
            let fg = (bg * diff_w + spec_g * spec).clamp(0.0, 1.0);
            let fb = (bb * diff_w + spec_b * spec).clamp(0.0, 1.0);

            pixels[idx] = (fr * 255.0).round() as u8;
            pixels[idx + 1] = (fg * 255.0).round() as u8;
            pixels[idx + 2] = (fb * 255.0).round() as u8;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

/// Derives a Bent Normal map by attenuating baked world normals with ambient occlusion bias.
#[must_use]
pub fn derive_bent_normal_map(world_normal: &PaintTexture, ao: &PaintTexture) -> PaintTexture {
    let mut out = PaintTexture::new(world_normal.width, world_normal.height, [128, 128, 255, 255]);
    let len = out.data.len().min(world_normal.data.len()).min(ao.data.len());
    for i in 0..len {
        let ao_f = ao.data[i][0] as f32 / 255.0;
        let nx = world_normal.data[i][0] as f32 / 255.0 * 2.0 - 1.0;
        let ny = world_normal.data[i][1] as f32 / 255.0 * 2.0 - 1.0;
        let nz = world_normal.data[i][2] as f32 / 255.0 * 2.0 - 1.0;
        let bx = nx * ao_f;
        let by = ny * ao_f + (1.0 - ao_f) * 0.25;
        let bz = nz * ao_f + (1.0 - ao_f) * 0.96;
        let inv = 1.0 / (bx * bx + by * by + bz * bz).sqrt().max(1e-6);
        out.data[i] = [
            (((bx * inv) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
            (((by * inv) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
            (((bz * inv) * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
            255,
        ];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_material_sphere_thumbnail_should_light_center_pixel() {
        let buf = render_material_sphere_thumbnail([200, 140, 80, 255], 120, 40, 32);
        assert_eq!(buf.len(), 32 * 32 * 4);
        let center_a = buf[(16 * 32 + 16) * 4 + 3];
        assert_eq!(center_a, 255);
        assert_eq!(buf[3], 0); // corner stays transparent
    }

    #[test]
    fn test_derive_bent_normal_map_should_match_dimensions() {
        let wn = PaintTexture::new(16, 16, [128, 128, 255, 255]);
        let ao = PaintTexture::new(16, 16, [180, 180, 180, 255]);
        let bn = derive_bent_normal_map(&wn, &ao);
        assert_eq!(bn.width, 16);
        assert_eq!(bn.height, 16);
    }
}
