//! World-space nearest-surface stroke re-projection when mesh topology or UVs change.

use core_math::{vec2, Vec2, Vec3};
use geo_kernel::{Mesh, PaintTexture};
use rayon::prelude::*;

use crate::layer_stack::{LayerStack, PainterLayer};

#[derive(Clone, Copy)]
struct TriSample {
    a: Vec3,
    b: Vec3,
    c: Vec3,
    uv_a: Vec2,
    uv_b: Vec2,
    uv_c: Vec2,
}

/// Transfers every layer's albedo, roughness, metallic, height, and optional mask
/// from `old_mesh`'s UV space to `new_mesh`'s UV space via nearest world-space surface lookup.
#[must_use]
pub fn reproject_layer_stack(
    old_mesh: &Mesh,
    new_mesh: &Mesh,
    old_stack: &LayerStack,
) -> LayerStack {
    let w = old_stack.width;
    let h = old_stack.height;
    let old_tris = extract_triangles(old_mesh);
    let new_tris = extract_triangles(new_mesh);
    if old_tris.is_empty() || new_tris.is_empty() {
        return old_stack.clone();
    }

    // Build a BVH over old_mesh triangles for fast nearest-surface lookup on high-poly meshes.
    let bvh = build_bvh(&old_tris);
    let mut world_pos: Vec<Option<Vec3>> = vec![None; w * h];
    for tri in &new_tris {
        rasterize_world_pos(tri, w, h, &mut world_pos);
    }

    let uv_map: Vec<Option<Vec2>> = world_pos
        .par_iter()
        .map(|opt_pos| {
            opt_pos.and_then(|pos| query_bvh_nearest_uv(&old_tris, &bvh, pos))
        })
        .collect();

    let mut new_layers = Vec::with_capacity(old_stack.layers.len());
    for layer in &old_stack.layers {
        new_layers.push(PainterLayer {
            name: layer.name.clone(),
            visible: layer.visible,
            opacity: layer.opacity,
            blend_mode: layer.blend_mode,
            mask_enabled: layer.mask_enabled,
            mask: layer.mask.as_ref().map(|m| sample_via_map(m, &uv_map, w, h)),
            anchor_name: layer.anchor_name.clone(),
            filters: layer.filters.clone(),
            albedo: sample_via_map(&layer.albedo, &uv_map, w, h),
            roughness: sample_via_map(&layer.roughness, &uv_map, w, h),
            metallic: sample_via_map(&layer.metallic, &uv_map, w, h),
            height: sample_via_map(&layer.height, &uv_map, w, h),
        });
    }

    LayerStack {
        width: w,
        height: h,
        layers: new_layers,
        active_index: old_stack.active_index,
        revision: old_stack.revision + 1,
    }
}

fn sample_via_map(
    src: &PaintTexture,
    uv_map: &[Option<Vec2>],
    width: usize,
    height: usize,
) -> PaintTexture {
    let mut out = PaintTexture::new(width, height, [0, 0, 0, 0]);
    out.data
        .par_iter_mut()
        .enumerate()
        .for_each(|(idx, dst)| {
            if let Some(uv) = uv_map[idx] {
                let u = uv.x.rem_euclid(1.0);
                let v = uv.y.rem_euclid(1.0);
                let sx = ((u * (src.width.saturating_sub(1)) as f32).round() as usize)
                    .min(src.width.saturating_sub(1));
                let sy = ((v * (src.height.saturating_sub(1)) as f32).round() as usize)
                    .min(src.height.saturating_sub(1));
                *dst = src.get_pixel(sx, sy);
            } else {
                *dst = src.data[idx.min(src.data.len().saturating_sub(1))];
            }
        });
    out
}

fn extract_triangles(mesh: &Mesh) -> Vec<TriSample> {
    let mut tris = Vec::with_capacity(mesh.faces.len() * 2);
    for face_key in mesh.faces.keys() {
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
            tris.push(TriSample {
                a: p0,
                b: p1,
                c: p2,
                uv_a: uvs[0],
                uv_b: uvs[i],
                uv_c: uvs[i + 1],
            });
        }
    }
    tris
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

fn rasterize_world_pos(tri: &TriSample, w: usize, h: usize, out: &mut [Option<Vec3>]) {
    let p0 = vec2(tri.uv_a.x.rem_euclid(1.0) * (w - 1) as f32, tri.uv_a.y.rem_euclid(1.0) * (h - 1) as f32);
    let p1 = vec2(tri.uv_b.x.rem_euclid(1.0) * (w - 1) as f32, tri.uv_b.y.rem_euclid(1.0) * (h - 1) as f32);
    let p2 = vec2(tri.uv_c.x.rem_euclid(1.0) * (w - 1) as f32, tri.uv_c.y.rem_euclid(1.0) * (h - 1) as f32);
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
            if w0 >= -0.01 && w1 >= -0.01 && w2 >= -0.01 {
                out[y * w + x] = Some(tri.a * w0 + tri.b * w1 + tri.c * w2);
            }
        }
    }
}

enum BvhNode {
    Leaf {
        min: Vec3,
        max: Vec3,
        indices: Vec<usize>,
    },
    Internal {
        min: Vec3,
        max: Vec3,
        left: Box<BvhNode>,
        right: Box<BvhNode>,
    },
}

fn tri_bounds(t: &TriSample) -> (Vec3, Vec3) {
    let min = Vec3::new(
        t.a.x.min(t.b.x).min(t.c.x),
        t.a.y.min(t.b.y).min(t.c.y),
        t.a.z.min(t.b.z).min(t.c.z),
    );
    let max = Vec3::new(
        t.a.x.max(t.b.x).max(t.c.x),
        t.a.y.max(t.b.y).max(t.c.y),
        t.a.z.max(t.b.z).max(t.c.z),
    );
    (min, max)
}

fn aabb_dist_sq(p: Vec3, min: Vec3, max: Vec3) -> f32 {
    let dx = (min.x - p.x).max(0.0).max(p.x - max.x);
    let dy = (min.y - p.y).max(0.0).max(p.y - max.y);
    let dz = (min.z - p.z).max(0.0).max(p.z - max.z);
    dx * dx + dy * dy + dz * dz
}

fn build_bvh(tris: &[TriSample]) -> Option<BvhNode> {
    if tris.is_empty() {
        return None;
    }
    let mut indices: Vec<usize> = (0..tris.len()).collect();
    Some(build_bvh_recursive(tris, &mut indices))
}

fn build_bvh_recursive(tris: &[TriSample], indices: &mut [usize]) -> BvhNode {
    let mut min = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let mut max = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
    for &i in indices.iter() {
        let (tmin, tmax) = tri_bounds(&tris[i]);
        min = Vec3::new(min.x.min(tmin.x), min.y.min(tmin.y), min.z.min(tmin.z));
        max = Vec3::new(max.x.max(tmax.x), max.y.max(tmax.y), max.z.max(tmax.z));
    }
    if indices.len() <= 8 {
        return BvhNode::Leaf {
            min,
            max,
            indices: indices.to_vec(),
        };
    }
    let extent = max - min;
    let axis = if extent.x >= extent.y && extent.x >= extent.z {
        0
    } else if extent.y >= extent.z {
        1
    } else {
        2
    };
    indices.sort_by(|&a, &b| {
        let ca = (tris[a].a + tris[a].b + tris[a].c) * (1.0 / 3.0);
        let cb = (tris[b].a + tris[b].b + tris[b].c) * (1.0 / 3.0);
        let (va, vb) = match axis {
            0 => (ca.x, cb.x),
            1 => (ca.y, cb.y),
            _ => (ca.z, cb.z),
        };
        va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mid = indices.len() / 2;
    let left = Box::new(build_bvh_recursive(tris, &mut indices[..mid]));
    let right = Box::new(build_bvh_recursive(tris, &mut indices[mid..]));
    BvhNode::Internal {
        min,
        max,
        left,
        right,
    }
}

fn query_bvh_nearest_uv(tris: &[TriSample], bvh: &Option<BvhNode>, p: Vec3) -> Option<Vec2> {
    let root = bvh.as_ref()?;
    let mut best_d2 = f32::MAX;
    let mut best_uv = None;
    query_node(root, tris, p, &mut best_d2, &mut best_uv);
    best_uv
}

fn query_node(
    node: &BvhNode,
    tris: &[TriSample],
    p: Vec3,
    best_d2: &mut f32,
    best_uv: &mut Option<Vec2>,
) {
    match node {
        BvhNode::Leaf { min, max, indices } => {
            if aabb_dist_sq(p, *min, *max) >= *best_d2 {
                return;
            }
            for &i in indices {
                let t = &tris[i];
                let (cp, bary) = closest_point_on_tri(p, t.a, t.b, t.c);
                let d2 = (p - cp).length_squared();
                if d2 < *best_d2 {
                    *best_d2 = d2;
                    *best_uv = Some(t.uv_a * bary[0] + t.uv_b * bary[1] + t.uv_c * bary[2]);
                }
            }
        }
        BvhNode::Internal {
            min,
            max,
            left,
            right,
        } => {
            if aabb_dist_sq(p, *min, *max) >= *best_d2 {
                return;
            }
            query_node(left, tris, p, best_d2, best_uv);
            query_node(right, tris, p, best_d2, best_uv);
        }
    }
}

fn closest_point_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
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
    (a + ab * v + ac * w, [1.0 - v - w, v, w])
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_reproject_layer_stack_should_preserve_dimensions_and_bump_revision() {
        let mut cube = create_cube(1.0);
        cube.generate_box_uv();
        let stack = LayerStack::new(64, 64);
        let projected = reproject_layer_stack(&cube, &cube, &stack);
        assert_eq!(projected.width, 64);
        assert_eq!(projected.height, 64);
        assert_eq!(projected.revision, stack.revision + 1);
    }
}
