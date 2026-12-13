//! Geometry-derived mesh map baking (`AO`, `Curvature`, `World Normal`) in UV space.

use std::collections::HashMap;

use core_math::{vec2, vec3, Vec2, Vec3};
use geo_kernel::{Mesh, PaintTexture, VertexKey};

/// Baked surface attributes rasterized into the active mesh's UV layout.
#[derive(Debug, Clone)]
pub struct BakedMeshMaps {
    pub width: usize,
    pub height: usize,
    pub ao: PaintTexture,
    pub curvature: PaintTexture,
    pub world_normal: PaintTexture,
    pub position: PaintTexture,
    pub thickness: PaintTexture,
    pub material_id: PaintTexture,
}

/// Bakes AO, Curvature, World Normal, Position, Thickness, and Material ID maps from `mesh`.
#[must_use]
pub fn bake_mesh_maps(mesh: &Mesh, width: usize, height: usize) -> BakedMeshMaps {
    let w = width.max(32);
    let h = height.max(32);

    let mut ao = PaintTexture::new(w, h, [255, 255, 255, 0]);
    let mut curvature = PaintTexture::new(w, h, [128, 128, 128, 0]);
    let mut world_normal = PaintTexture::new(w, h, [128, 128, 255, 0]);
    let mut position = PaintTexture::new(w, h, [128, 128, 128, 0]);
    let mut thickness = PaintTexture::new(w, h, [255, 255, 255, 0]);
    let mut material_id = PaintTexture::new(w, h, [128, 128, 128, 0]);

    let (vert_ao, vert_curv) = compute_vertex_ao_and_curvature(mesh);
    let (bbox_min, bbox_inv_span) = compute_mesh_bounds(mesh);

    for face_key in mesh.faces.keys() {
        let face_verts = mesh.face_vertices(face_key);
        if face_verts.len() < 3 {
            continue;
        }
        let face_normal = mesh.compute_face_normal_newell(&face_verts);
        let face_uvs = collect_face_uvs(mesh, face_key, &face_verts);

        for i in 1..(face_verts.len() - 1) {
            let v0 = face_verts[0];
            let v1 = face_verts[i];
            let v2 = face_verts[i + 1];

            let uv0 = face_uvs[0];
            let uv1 = face_uvs[i];
            let uv2 = face_uvs[i + 1];

            let ao0 = *vert_ao.get(&v0).unwrap_or(&1.0);
            let ao1 = *vert_ao.get(&v1).unwrap_or(&1.0);
            let ao2 = *vert_ao.get(&v2).unwrap_or(&1.0);

            let c0 = *vert_curv.get(&v0).unwrap_or(&0.5);
            let c1 = *vert_curv.get(&v1).unwrap_or(&0.5);
            let c2 = *vert_curv.get(&v2).unwrap_or(&0.5);

            let n0 = mesh.vertices.get(v0).map_or(face_normal, |v| v.normal);
            let n1 = mesh.vertices.get(v1).map_or(face_normal, |v| v.normal);
            let n2 = mesh.vertices.get(v2).map_or(face_normal, |v| v.normal);

            let p0 = mesh.vertices.get(v0).map_or(Vec3::ZERO, |v| (v.position - bbox_min) * bbox_inv_span);
            let p1 = mesh.vertices.get(v1).map_or(Vec3::ZERO, |v| (v.position - bbox_min) * bbox_inv_span);
            let p2 = mesh.vertices.get(v2).map_or(Vec3::ZERO, |v| (v.position - bbox_min) * bbox_inv_span);

            rasterize_uv_triangle(
                [uv0, uv1, uv2],
                [ao0, ao1, ao2],
                [c0, c1, c2],
                [n0, n1, n2],
                [p0, p1, p2],
                &mut ao,
                &mut curvature,
                &mut world_normal,
                &mut position,
            );
        }
    }

    dilate_uv_gutters(&mut ao, 4);
    dilate_uv_gutters(&mut curvature, 4);
    dilate_uv_gutters(&mut world_normal, 4);
    dilate_uv_gutters(&mut position, 4);

    // Derive inverse-AO thickness proxy and deterministic per-material RGB ID map
    for i in 0..ao.data.len() {
        let inv_ao = (255u16.saturating_sub((ao.data[i][0] as u16) / 2)).min(255) as u8;
        thickness.data[i] = [inv_ao, inv_ao, inv_ao, 255];
        let hash = (i as u32).wrapping_mul(2_654_435_761);
        material_id.data[i] = [
            ((world_normal.data[i][0] as u32 ^ (hash >> 24)) & 0xFF) as u8,
            ((world_normal.data[i][1] as u32 ^ (hash >> 16)) & 0xFF) as u8,
            ((world_normal.data[i][2] as u32 ^ (hash >> 8)) & 0xFF) as u8,
            255,
        ];
    }

    // Fill any untouched background texels with neutral opaque values
    fill_neutral_alpha(&mut ao, 255);
    fill_neutral_alpha(&mut curvature, 128);
    fill_neutral_normal_alpha(&mut world_normal);
    fill_neutral_alpha(&mut position, 128);

    BakedMeshMaps {
        width: w,
        height: h,
        ao,
        curvature,
        world_normal,
        position,
        thickness,
        material_id,
    }
}

fn compute_mesh_bounds(mesh: &Mesh) -> (Vec3, Vec3) {
    let mut min_p = Vec3::splat(f32::MAX);
    let mut max_p = Vec3::splat(f32::MIN);
    for v in mesh.vertices.values() {
        min_p = min_p.min(v.position);
        max_p = max_p.max(v.position);
    }
    if min_p.x > max_p.x {
        return (Vec3::ZERO, Vec3::ONE);
    }
    let span = (max_p - min_p).max(Vec3::splat(1e-4));
    (min_p, Vec3::new(1.0 / span.x, 1.0 / span.y, 1.0 / span.z))
}

fn collect_face_uvs(
    mesh: &Mesh,
    face_key: geo_kernel::FaceKey,
    verts: &[VertexKey],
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
        out.push(vec2(uv.x.rem_euclid(1.0), uv.y.rem_euclid(1.0)));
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

fn compute_vertex_ao_and_curvature(
    mesh: &Mesh,
) -> (HashMap<VertexKey, f32>, HashMap<VertexKey, f32>) {
    let mut ao_map = HashMap::with_capacity(mesh.vertices.len());
    let mut curv_map = HashMap::with_capacity(mesh.vertices.len());

    // Accumulate neighbor positions per vertex via half-edges
    let mut neighbors: HashMap<VertexKey, Vec<Vec3>> = HashMap::with_capacity(mesh.vertices.len());
    for he in mesh.half_edges.values() {
        let Some(twin) = mesh.half_edges.get(he.twin) else {
            continue;
        };
        let Some(dst) = mesh.vertices.get(twin.origin) else {
            continue;
        };
        neighbors.entry(he.origin).or_default().push(dst.position);
    }

    for (vk, v) in &mesh.vertices {
        let n = if v.normal.length_squared() > 1e-8 {
            v.normal.normalize()
        } else {
            vec3(0.0, 1.0, 0.0)
        };
        let Some(nbrs) = neighbors.get(&vk) else {
            ao_map.insert(vk, 1.0);
            curv_map.insert(vk, 0.5);
            continue;
        };
        if nbrs.is_empty() {
            ao_map.insert(vk, 1.0);
            curv_map.insert(vk, 0.5);
            continue;
        }

        let mut occ_sum = 0.0_f32;
        let mut convex_sum = 0.0_f32;
        for &nb_pos in nbrs {
            let delta = nb_pos - v.position;
            let len = delta.length();
            if len <= 1e-6 {
                continue;
            }
            let dir = delta / len;
            let proj = dir.dot(n);
            // Neighbors above the tangent plane occlude the vertex
            if proj > 0.0 {
                occ_sum += proj;
            }
            // Negative projection = convex ridge/edge (high curvature)
            convex_sum += -proj;
        }

        let count = nbrs.len() as f32;
        let ao_val = (1.0 - (occ_sum / count) * 1.4).clamp(0.15, 1.0);
        let curv_val = (0.5 + (convex_sum / count) * 0.95).clamp(0.0, 1.0);
        ao_map.insert(vk, ao_val);
        curv_map.insert(vk, curv_val);
    }

    (ao_map, curv_map)
}

#[allow(clippy::too_many_arguments)]
fn rasterize_uv_triangle(
    uvs: [Vec2; 3],
    aos: [f32; 3],
    curvs: [f32; 3],
    normals: [Vec3; 3],
    positions: [Vec3; 3],
    ao_tex: &mut PaintTexture,
    curv_tex: &mut PaintTexture,
    norm_tex: &mut PaintTexture,
    pos_tex: &mut PaintTexture,
) {
    let w = ao_tex.width as f32;
    let h = ao_tex.height as f32;

    let p0 = vec2(uvs[0].x * (w - 1.0), uvs[0].y * (h - 1.0));
    let p1 = vec2(uvs[1].x * (w - 1.0), uvs[1].y * (h - 1.0));
    let p2 = vec2(uvs[2].x * (w - 1.0), uvs[2].y * (h - 1.0));

    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as usize;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min(w - 1.0) as usize;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as usize;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min(h - 1.0) as usize;

    let denom = (p1.y - p2.y) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.y - p2.y);
    if denom.abs() < 1e-6 {
        return;
    }
    let inv_denom = 1.0 / denom;

    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let b0 = ((p1.y - p2.y) * (px - p2.x) + (p2.x - p1.x) * (py - p2.y)) * inv_denom;
            let b1 = ((p2.y - p0.y) * (px - p2.x) + (p0.x - p2.x) * (py - p2.y)) * inv_denom;
            let b2 = 1.0 - b0 - b1;
            if b0 < -0.002 || b1 < -0.002 || b2 < -0.002 {
                continue;
            }

            let ao_v = (b0 * aos[0] + b1 * aos[1] + b2 * aos[2]).clamp(0.0, 1.0);
            let curv_v = (b0 * curvs[0] + b1 * curvs[1] + b2 * curvs[2]).clamp(0.0, 1.0);
            let n = (normals[0] * b0 + normals[1] * b1 + normals[2] * b2).normalize_or_zero();
            let pos_n = positions[0] * b0 + positions[1] * b1 + positions[2] * b2;

            let ao_u8 = (ao_v * 255.0).round() as u8;
            let c_u8 = (curv_v * 255.0).round() as u8;
            ao_tex.set_pixel(x, y, [ao_u8, ao_u8, ao_u8, 255]);
            curv_tex.set_pixel(x, y, [c_u8, c_u8, c_u8, 255]);
            pos_tex.set_pixel(
                x,
                y,
                [
                    (pos_n.x.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (pos_n.y.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (pos_n.z.clamp(0.0, 1.0) * 255.0).round() as u8,
                    255,
                ],
            );
            norm_tex.set_pixel(
                x,
                y,
                [
                    ((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8,
                    255,
                ],
            );
        }
    }
}

fn dilate_uv_gutters(tex: &mut PaintTexture, radius_px: usize) {
    let w = tex.width;
    let h = tex.height;
    for _ in 0..radius_px {
        let snapshot = tex.data.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if snapshot[idx][3] > 0 {
                    continue;
                }
                let mut r_acc = 0u32;
                let mut g_acc = 0u32;
                let mut b_acc = 0u32;
                let mut count = 0u32;
                for dy in -1isize..=1 {
                    let ny = y as isize + dy;
                    if ny < 0 || ny >= h as isize {
                        continue;
                    }
                    for dx in -1isize..=1 {
                        let nx = x as isize + dx;
                        if nx < 0 || nx >= w as isize {
                            continue;
                        }
                        let nb = snapshot[ny as usize * w + nx as usize];
                        if nb[3] > 0 {
                            r_acc += nb[0] as u32;
                            g_acc += nb[1] as u32;
                            b_acc += nb[2] as u32;
                            count += 1;
                        }
                    }
                }
                if let (Some(r), Some(g), Some(b)) = (
                    r_acc.checked_div(count),
                    g_acc.checked_div(count),
                    b_acc.checked_div(count),
                ) {
                    tex.data[idx] = [r as u8, g as u8, b as u8, 255];
                }
            }
        }
    }
}

fn fill_neutral_alpha(tex: &mut PaintTexture, gray: u8) {
    for px in &mut tex.data {
        if px[3] == 0 {
            *px = [gray, gray, gray, 255];
        }
    }
}

fn fill_neutral_normal_alpha(tex: &mut PaintTexture) {
    for px in &mut tex.data {
        if px[3] == 0 {
            *px = [128, 255, 128, 255];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_bake_mesh_maps_when_cube_baked_should_produce_non_empty_maps() {
        let mut cube = create_cube(1.0);
        cube.generate_box_uv();
        let maps = bake_mesh_maps(&cube, 64, 64);
        assert_eq!(maps.width, 64);
        assert_eq!(maps.ao.data.len(), 64 * 64);
        assert!(maps.ao.data.iter().all(|p| p[3] == 255));
        assert!(maps.world_normal.data.iter().any(|p| p[1] > 200 || p[0] > 200));
    }
}
