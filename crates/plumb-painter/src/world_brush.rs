//! World-space 3D spherical brush projection eliminating UV island seam breaks.

use core_math::{vec2, Vec2, Vec3};
use geo_kernel::{Mesh, PaintBlendMode, PaintTexture};
use rayon::prelude::*;

/// Cached UV-texel-to-3D-object-space position lookup table for zero-seam 3D painting.
#[derive(Debug, Clone)]
pub struct WorldPositionCache {
    pub width: usize,
    pub height: usize,
    pub positions: Vec<Option<Vec3>>,
}

impl WorldPositionCache {
    /// Rasterizes `mesh`'s triangles in UV space to record the 3D position of every covered texel.
    #[must_use]
    pub fn build(mesh: &Mesh, width: usize, height: usize) -> Self {
        Self::build_filtered(mesh, width, height, None)
    }

    /// Rasterizes `mesh`'s triangles filtered by optional `material_filter` slot.
    #[must_use]
    pub fn build_filtered(
        mesh: &Mesh,
        width: usize,
        height: usize,
        material_filter: Option<u32>,
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let mut positions = vec![None; w * h];

        for face_key in mesh.faces.keys() {
            if let Some(slot) = material_filter {
                if mesh.faces.get(face_key).is_some_and(|f| f.material_id != slot) {
                    continue;
                }
            }
            let verts = mesh.face_vertices(face_key);
            if verts.len() < 3 {
                continue;
            }
            let uvs = collect_face_uvs(mesh, face_key, &verts);
            let Some(p0) = mesh.vertices.get(verts[0]).map(|v| v.position) else {
                continue;
            };
            for i in 1..(verts.len() - 1) {
                let (Some(p1), Some(p2)) = (
                    mesh.vertices.get(verts[i]).map(|v| v.position),
                    mesh.vertices.get(verts[i + 1]).map(|v| v.position),
                ) else {
                    continue;
                };
                rasterize_tri_pos(
                    [p0, p1, p2],
                    [uvs[0], uvs[i], uvs[i + 1]],
                    w,
                    h,
                    &mut positions,
                );
            }
        }
        dilate_positions(&mut positions, w, h, 2);
        Self {
            width: w,
            height: h,
            positions,
        }
    }
}

/// Stamps a 4-channel Material Brush dab (`albedo`, `roughness`, `metallic`, `height`)
/// in 3D world space across all UV islands simultaneously.
#[allow(clippy::too_many_arguments)]
pub fn stamp_world_space_material_dab(
    cache: &WorldPositionCache,
    layer: &mut crate::layer_stack::PainterLayer,
    local_hit: Vec3,
    radius_3d: f32,
    strength: f32,
    albedo_rgba: [u8; 4],
    roughness_byte: u8,
    metallic_byte: u8,
    height_byte: u8,
    blend_mode: PaintBlendMode,
) {
    stamp_world_space_dab(
        cache,
        &mut layer.albedo,
        local_hit,
        radius_3d,
        strength,
        albedo_rgba,
        blend_mode,
    );
    stamp_world_space_dab(
        cache,
        &mut layer.roughness,
        local_hit,
        radius_3d,
        strength,
        [roughness_byte, roughness_byte, roughness_byte, 255],
        blend_mode,
    );
    stamp_world_space_dab(
        cache,
        &mut layer.metallic,
        local_hit,
        radius_3d,
        strength,
        [metallic_byte, metallic_byte, metallic_byte, 255],
        blend_mode,
    );
    stamp_world_space_dab(
        cache,
        &mut layer.height,
        local_hit,
        radius_3d,
        strength,
        [height_byte, height_byte, height_byte, 255],
        blend_mode,
    );
}

/// Stamps a 3D spherical brush dab directly across all UV islands within `radius_3d` of `local_hit`.
pub fn stamp_world_space_dab(
    cache: &WorldPositionCache,
    tex: &mut PaintTexture,
    local_hit: Vec3,
    radius_3d: f32,
    strength: f32,
    color_rgba: [u8; 4],
    blend_mode: PaintBlendMode,
) {
    let r = radius_3d.max(1e-4);
    let r2 = r * r;
    let s = strength.clamp(0.0, 1.0);
    let len = tex.data.len().min(cache.positions.len());

    tex.data[..len]
        .par_iter_mut()
        .zip(cache.positions[..len].par_iter())
        .for_each(|(px, opt_pos)| {
            let Some(pos) = *opt_pos else {
                return;
            };
            let d2 = (pos - local_hit).length_squared();
            if d2 > r2 {
                return;
            }
            let t = (1.0 - d2.sqrt() / r).clamp(0.0, 1.0);
            let w = (t * t * (3.0 - 2.0 * t) * s).clamp(0.0, 1.0);
            *px = blend_pixel(*px, color_rgba, w, blend_mode);
        });
}

fn blend_pixel(dst: [u8; 4], src: [u8; 4], w: f32, mode: PaintBlendMode) -> [u8; 4] {
    let inv = 1.0 - w;
    let lerp = |a: u8, b: u8| ((a as f32 * inv + b as f32 * w).clamp(0.0, 255.0)).round() as u8;
    match mode {
        PaintBlendMode::Mix => [
            lerp(dst[0], src[0]),
            lerp(dst[1], src[1]),
            lerp(dst[2], src[2]),
            dst[3].max((w * 255.0) as u8),
        ],
        PaintBlendMode::Add => [
            (dst[0] as f32 + src[0] as f32 * w).min(255.0) as u8,
            (dst[1] as f32 + src[1] as f32 * w).min(255.0) as u8,
            (dst[2] as f32 + src[2] as f32 * w).min(255.0) as u8,
            dst[3].max((w * 255.0) as u8),
        ],
        PaintBlendMode::Multiply => [
            lerp(dst[0], ((dst[0] as f32 * src[0] as f32) / 255.0) as u8),
            lerp(dst[1], ((dst[1] as f32 * src[1] as f32) / 255.0) as u8),
            lerp(dst[2], ((dst[2] as f32 * src[2] as f32) / 255.0) as u8),
            dst[3].max((w * 255.0) as u8),
        ],
        PaintBlendMode::Screen => {
            let scr = |a: u8, b: u8| {
                255 - (((255 - a) as u16 * (255 - b) as u16) / 255) as u8
            };
            [
                lerp(dst[0], scr(dst[0], src[0])),
                lerp(dst[1], scr(dst[1], src[1])),
                lerp(dst[2], scr(dst[2], src[2])),
                dst[3].max((w * 255.0) as u8),
            ]
        }
        PaintBlendMode::Erase => [
            dst[0],
            dst[1],
            dst[2],
            (dst[3] as f32 * (1.0 - w)).clamp(0.0, 255.0) as u8,
        ],
    }
}

fn collect_face_uvs(
    mesh: &Mesh,
    face_key: geo_kernel::FaceKey,
    verts: &[geo_kernel::VertexKey],
) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(verts.len());
    let Some(face) = mesh.faces.get(face_key) else {
        return vec![vec2(0.0, 0.0); verts.len()];
    };
    let mut curr = face.half_edge;
    let start = curr;
    for _ in 0..verts.len() {
        let uv = mesh
            .half_edges
            .get(curr)
            .and_then(|he| {
                he.loop_uv
                    .or_else(|| mesh.vertices.get(he.origin).map(|v| vec2(v.uv.x, v.uv.y)))
            })
            .unwrap_or(vec2(0.0, 0.0));
        out.push(uv);
        if let Some(he) = mesh.half_edges.get(curr) {
            curr = he.next;
            if curr == start {
                break;
            }
        } else {
            break;
        }
    }
    while out.len() < verts.len() {
        out.push(vec2(0.0, 0.0));
    }
    out
}

fn rasterize_tri_pos(
    pos: [Vec3; 3],
    uv: [Vec2; 3],
    w: usize,
    h: usize,
    out: &mut [Option<Vec3>],
) {
    let map_uv = |v: f32| -> f32 {
        let wrapped = if !(0.0..=1.0).contains(&v) {
            v.rem_euclid(1.0)
        } else {
            v
        };
        wrapped.clamp(0.0, 1.0)
    };
    let p0 = vec2(map_uv(uv[0].x) * (w - 1) as f32, map_uv(uv[0].y) * (h - 1) as f32);
    let p1 = vec2(map_uv(uv[1].x) * (w - 1) as f32, map_uv(uv[1].y) * (h - 1) as f32);
    let p2 = vec2(map_uv(uv[2].x) * (w - 1) as f32, map_uv(uv[2].y) * (h - 1) as f32);
    let denom = (p1.y - p2.y) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.y - p2.y);
    if denom.abs() < 1e-6 {
        return;
    }
    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as usize;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min((w - 1) as f32) as usize;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as usize;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min((h - 1) as f32) as usize;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let fx = x as f32;
            let fy = y as f32;
            let w0 = ((p1.y - p2.y) * (fx - p2.x) + (p2.x - p1.x) * (fy - p2.y)) / denom;
            let w1 = ((p2.y - p0.y) * (fx - p2.x) + (p0.x - p2.x) * (fy - p2.y)) / denom;
            let w2 = 1.0 - w0 - w1;
            if w0 >= -0.02 && w1 >= -0.02 && w2 >= -0.02 {
                out[y * w + x] = Some(pos[0] * w0 + pos[1] * w1 + pos[2] * w2);
            }
        }
    }
}

fn dilate_positions(positions: &mut [Option<Vec3>], w: usize, h: usize, passes: usize) {
    for _ in 0..passes {
        let snap = positions.to_vec();
        for y in 0..h {
            for x in 0..w {
                if snap[y * w + x].is_some() {
                    continue;
                }
                'nb: for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                            if let Some(p) = snap[ny as usize * w + nx as usize] {
                                positions[y * w + x] = Some(p);
                                break 'nb;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_world_space_dab_should_paint_texels_across_seams() {
        let mut cube = create_cube(2.0);
        for he in cube.half_edges.values_mut() {
            he.loop_uv = None;
        }
        for v in cube.vertices.values_mut() {
            let u_off = if v.position.z >= 0.0 { 0.05 } else { 0.55 };
            v.uv = vec2(
                (v.position.x + 1.0) * 0.18 + u_off,
                (v.position.y + 1.0) * 0.4 + 0.1,
            );
        }
        let cache = WorldPositionCache::build(&cube, 64, 64);
        let hit = cache.positions.iter().flatten().next().copied();
        assert!(hit.is_some());
        let mut tex = PaintTexture::new(64, 64, [0, 0, 0, 255]);
        stamp_world_space_dab(
            &cache,
            &mut tex,
            hit.unwrap_or(Vec3::ZERO),
            0.8,
            1.0,
            [255, 100, 50, 255],
            PaintBlendMode::Mix,
        );
        assert!(tex.data.iter().any(|px| px[0] > 200));
    }
}
