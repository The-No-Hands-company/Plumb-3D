//! Unified 3D viewport raycast brush engine sharing 4-channel stamps, alphas,
//! lazy-mouse stabilization, sparse 64x64 tile undo, and UDIM tile routing.

use core_math::{vec2, Vec2, Vec3};
use geo_kernel::{Mesh, PaintBlendMode, PaintChannel};

use crate::brush_alphas::{stamp_brush_2d_with_custom, BrushAlphaStamp, CustomAlphaImage};
use crate::material_brush::{stamp_material_dab_2d, MaterialBrushPreset};
use crate::painter_state::PainterSession;
use crate::tile_history::TileTarget;
use crate::weathering_brush::{stamp_weathering_dab, WeatheringBrushKind};
use crate::world_brush::{
    stamp_world_space_dab, stamp_world_space_material_dab, WorldPositionCache,
};

/// Parameters for one unified 3D dab projected onto the mesh's UV layout.
pub struct Dab3dParams {
    pub local_hit: Vec3,
    pub radius_uv: f32,
    pub strength: f32,
    pub color_rgba: [u8; 4],
    pub blend_mode: PaintBlendMode,
    pub channel: PaintChannel,
    pub editing_mask: bool,
    pub symmetry: [bool; 3],
    pub weathering: Option<WeatheringBrushKind>,
    pub stamp: BrushAlphaStamp,
    pub custom_alpha: Option<CustomAlphaImage>,
    pub material_brush: Option<MaterialBrushPreset>,
    pub submesh_filter: Option<u32>,
}

/// Resolves the UV coordinate `[u, v]` on `mesh` closest to `local_hit` using triangle barycentrics.
#[must_use]
pub fn find_closest_uv_on_mesh(mesh: &Mesh, local_hit: Vec3) -> Option<Vec2> {
    find_closest_uv_on_mesh_filtered(mesh, local_hit, None)
}

/// Resolves the UV coordinate `[u, v]` on `mesh` closest to `local_hit`, optionally restricted to `material_filter`.
#[must_use]
pub fn find_closest_uv_on_mesh_filtered(
    mesh: &Mesh,
    local_hit: Vec3,
    material_filter: Option<u32>,
) -> Option<Vec2> {
    let mut best_dist_sq = f32::MAX;
    let mut best_uv = None;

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
        let p0 = mesh.vertices.get(verts[0])?.position;

        for i in 1..(verts.len() - 1) {
            let p1 = mesh.vertices.get(verts[i])?.position;
            let p2 = mesh.vertices.get(verts[i + 1])?.position;
            let (cp, bary) = closest_point_on_triangle(local_hit, p0, p1, p2);
            let d2 = (local_hit - cp).length_squared();
            if d2 < best_dist_sq {
                best_dist_sq = d2;
                let uv = uvs[0] * bary[0] + uvs[i] * bary[1] + uvs[i + 1] * bary[2];
                best_uv = Some(uv);
            }
        }
    }
    best_uv
}

/// Applies one unified dab to `session` at `params.local_hit`, routing across UDIM tiles
/// and recording sparse `64x64` dirty-tile undo patches.
pub fn apply_unified_3d_dab(mesh: &Mesh, session: &mut PainterSession, params: &Dab3dParams) -> bool {
    let Some(raw_uv) =
        find_closest_uv_on_mesh_filtered(mesh, params.local_hit, params.submesh_filter)
    else {
        return false;
    };

    // Route cross-UDIM tile if integer UV coordinates map to an existing tile (1001, 1002, ...)
    let tile_u = raw_uv.x.floor().max(0.0) as u32;
    let tile_v = raw_uv.y.floor().max(0.0) as u32;
    if let Ok(target_tile) = geo_kernel::uv::udim::UdimTileId::from_grid(tile_u.min(9), tile_v) {
        if target_tile != session.udim_tiles.active_tile
            && session.udim_tiles.tiles.contains_key(&target_tile)
        {
            let prev = session.udim_tiles.active_tile;
            session.udim_tiles.tiles.insert(prev, session.stack.clone());
            if let Some(next_stack) = session.udim_tiles.tiles.get(&target_tile).cloned() {
                session.stack = next_stack;
                session.udim_tiles.active_tile = target_tile;
                session.preview_revision = 0;
            }
        }
    }

    let u_local = raw_uv.x.rem_euclid(1.0);
    let v_local = raw_uv.y.rem_euclid(1.0);
    let Some([u, v]) = session.stabilizer.update([u_local, v_local]) else {
        return false;
    };

    let layer_idx = session.stack.active_index;
    let target_kind = if params.editing_mask {
        TileTarget::Mask
    } else {
        match params.channel {
            PaintChannel::Albedo => TileTarget::Albedo,
            PaintChannel::Roughness => TileTarget::Roughness,
            PaintChannel::Metallic => TileTarget::Metallic,
            PaintChannel::Height => TileTarget::Height,
        }
    };
    let before = session.stack.active_layer_mut().and_then(|l| {
        if params.editing_mask {
            l.mask.clone()
        } else {
            Some(l.channel(params.channel).clone())
        }
    });

    if session.editing_skew {
        let w = session.stack.width;
        let h = session.stack.height;
        let skew = session
            .skew_map
            .get_or_insert_with(|| geo_kernel::PaintTexture::new(w, h, [128, 128, 255, 255]));
        stamp_brush_2d_with_custom(
            skew,
            u,
            v,
            params.radius_uv,
            params.strength,
            params.color_rgba,
            params.blend_mode,
            params.stamp,
            params.custom_alpha.as_ref(),
        );
        return true;
    }

    let Some(layer) = session.stack.active_layer_mut() else {
        return false;
    };

    if params.editing_mask {
        let Some(mask) = layer.mask.as_mut() else {
            return false;
        };
        stamp_brush_2d_with_custom(
            mask,
            u,
            v,
            params.radius_uv,
            params.strength,
            params.color_rgba,
            params.blend_mode,
            params.stamp,
            params.custom_alpha.as_ref(),
        );
    } else if session.use_world_projection && params.custom_alpha.is_none() {
        let w = layer.albedo.width;
        let h = layer.albedo.height;
        let cache_needs_rebuild = session
            .world_cache
            .as_ref()
            .is_none_or(|c| c.width != w || c.height != h);
        if cache_needs_rebuild {
            session.world_cache = Some(WorldPositionCache::build_filtered(
                mesh,
                w,
                h,
                params.submesh_filter,
            ));
        }
        let catalog_channels = session
            .active_catalog_id
            .and_then(|id| session.catalog.get(id))
            .map(|m| (m.base_rgba, m.roughness, m.metallic, m.height));
        if let (Some(cache), Some(layer_mut)) =
            (session.world_cache.as_ref(), session.stack.active_layer_mut())
        {
            let smooth_hit = if session.stabilizer.enabled {
                let alpha = (1.0 - session.stabilizer.smoothing).clamp(0.08, 1.0);
                let next = session
                    .stabilizer_3d
                    .map_or(params.local_hit, |prev| prev.lerp(params.local_hit, alpha));
                session.stabilizer_3d = Some(next);
                next
            } else {
                params.local_hit
            };
            let radius_3d = (params.radius_uv * 4.0).clamp(0.04, 1.5);
            let hits = collect_symmetrical_hits(smooth_hit, params.symmetry);
            for hit in hits {
                if let Some(w_kind) = params.weathering {
                    stamp_weathering_dab(
                        w_kind,
                        cache,
                        layer_mut,
                        hit,
                        radius_3d,
                        params.strength,
                    );
                } else if let Some(preset) = params.material_brush {
                    let (albedo, rough, metal, height) = preset.channels();
                    stamp_world_space_material_dab(
                        cache,
                        layer_mut,
                        hit,
                        radius_3d,
                        params.strength,
                        albedo,
                        rough,
                        metal,
                        height,
                        params.blend_mode,
                    );
                } else if let Some((albedo, rough, metal, height)) = catalog_channels {
                    stamp_world_space_material_dab(
                        cache,
                        layer_mut,
                        hit,
                        radius_3d,
                        params.strength,
                        albedo,
                        rough,
                        metal,
                        height,
                        params.blend_mode,
                    );
                } else {
                    stamp_world_space_dab(
                        cache,
                        layer_mut.channel_mut(params.channel),
                        hit,
                        radius_3d,
                        params.strength,
                        params.color_rgba,
                        params.blend_mode,
                    );
                }
            }
        }
    } else if let Some(preset) = params.material_brush {
        let (albedo, rough, metal, height) = preset.channels();
        stamp_material_dab_2d(
            layer,
            u,
            v,
            params.radius_uv,
            params.strength,
            albedo,
            rough,
            metal,
            height,
            params.blend_mode,
            params.stamp,
            params.custom_alpha.as_ref(),
        );
    } else {
        stamp_brush_2d_with_custom(
            layer.channel_mut(params.channel),
            u,
            v,
            params.radius_uv,
            params.strength,
            params.color_rgba,
            params.blend_mode,
            params.stamp,
            params.custom_alpha.as_ref(),
        );
    }

    session.stack.mark_dirty();
    if let Some(ref before_tex) = before {
        if let Some(after_tex) = session.stack.layers.get(layer_idx).and_then(|l| {
            if params.editing_mask {
                l.mask.as_ref()
            } else {
                Some(l.channel(params.channel))
            }
        }) {
            session
                .tile_history
                .record_diff(layer_idx, target_kind, before_tex, after_tex);
        }
    }
    true
}

fn collect_symmetrical_hits(hit: Vec3, sym: [bool; 3]) -> Vec<Vec3> {
    let mut pts = vec![hit];
    if sym[0] {
        for i in 0..pts.len() {
            let p = pts[i];
            pts.push(Vec3::new(-p.x, p.y, p.z));
        }
    }
    if sym[1] {
        for i in 0..pts.len() {
            let p = pts[i];
            pts.push(Vec3::new(p.x, -p.y, p.z));
        }
    }
    if sym[2] {
        for i in 0..pts.len() {
            let p = pts[i];
            pts.push(Vec3::new(p.x, p.y, -p.z));
        }
    }
    pts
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
                he.loop_uv.or_else(|| {
                    mesh.vertices
                        .get(he.origin)
                        .map(|v| vec2(v.uv.x, v.uv.y))
                })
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

fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3).max(1e-8);
        return (a + ab * v, [1.0 - v, v, 0.0]);
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6).max(1e-8);
        return (a + ac * w, [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)).max(1e-8);
        return (b + (c - b) * w, [0.0, 1.0 - w, w]);
    }
    let denom = 1.0 / (va + vb + vc).max(1e-8);
    let v = vb * denom;
    let w = vc * denom;
    let u = 1.0 - v - w;
    (a + ab * v + ac * w, [u, v, w])
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_find_closest_uv_when_hit_on_cube_face_should_return_unit_uv() {
        let mut cube = create_cube(2.0);
        cube.generate_box_uv();
        let uv = find_closest_uv_on_mesh(&cube, Vec3::new(0.0, 1.0, 0.0));
        assert!(uv.is_some());
        if let Some(u) = uv {
            assert!(u.x.is_finite() && u.y.is_finite());
        }
    }
}
