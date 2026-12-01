//! Mesh Detail Projection (v2.18.0).
//!
//! Transfer surface detail — position offsets, normals, vertex colours — from a
//! high-resolution source mesh onto a lower-resolution target. This is the
//! sculpt-mode equivalent of ZBrush's ZProject brush and Blender's
//! "Transfer Mesh Data" operator.
//!
//! The algorithm finds the nearest source vertex to each target vertex (using a
//! linear scan or the caller's spatial hash) and applies:
//! - **project_detail_from**: offset target positions by the source normal-delta
//!   (source_pos - nearest_source_pos along source normal).
//! - **transfer_vertex_colors**: copy source vertex colour to target.
//! - **transfer_sculpt_mask**: copy source sculpt_mask to target.
//! - **snap_to_surface**: pull each target vertex onto the nearest point on the
//!   source mesh surface (not just nearest vertex — projects onto the triangle).

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

impl Mesh {
    /// For each vertex in `self`, find the nearest vertex in `source` and
    /// offset `self` along the source normal by `source.position - nearest.position`.
    /// `search_radius` limits the search; vertices with no source within radius
    /// are left unchanged. `strength` ∈ [0, 1] blends the effect.
    pub fn project_detail_from(&mut self, source: &Mesh, search_radius: f32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let r2 = search_radius * search_radius;

        let target_keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in target_keys {
            let Some(tv) = self.vertices.get(vk) else { continue };
            let tp = tv.position;
            let mask_resist = tv.sculpt_mask;

            // Find nearest source vertex within radius.
            let best = source.vertices.iter()
                .filter(|(_, sv)| (sv.position - tp).length_squared() < r2)
                .min_by(|(_, a), (_, b)| {
                    let da = (a.position - tp).length_squared();
                    let db = (b.position - tp).length_squared();
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                });

            if let Some((_, sv)) = best {
                let delta = sv.position - tp;
                let along_normal = sv.normal.dot(delta);
                let offset = sv.normal * along_normal;
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position += offset * strength * (1.0 - mask_resist);
                }
            }
        }
        self.update_normals();
    }

    /// Copy vertex colours from `source` to `self` based on nearest-vertex lookup.
    pub fn transfer_vertex_colors(&mut self, source: &Mesh, search_radius: f32) {
        let r2 = search_radius * search_radius;
        let target_keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in target_keys {
            let Some(tv) = self.vertices.get(vk) else { continue };
            let tp = tv.position;
            let best = source.vertices.iter()
                .filter(|(_, sv)| (sv.position - tp).length_squared() < r2)
                .min_by(|(_, a), (_, b)| {
                    (a.position - tp).length_squared()
                        .partial_cmp(&(b.position - tp).length_squared())
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            if let Some((_, sv)) = best {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.color = sv.color;
                }
            }
        }
    }

    /// Copy sculpt mask values from `source` to `self` based on nearest-vertex lookup.
    pub fn transfer_sculpt_mask(&mut self, source: &Mesh, search_radius: f32) {
        let r2 = search_radius * search_radius;
        let target_keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in target_keys {
            let Some(tv) = self.vertices.get(vk) else { continue };
            let tp = tv.position;
            let best = source.vertices.iter()
                .filter(|(_, sv)| (sv.position - tp).length_squared() < r2)
                .min_by(|(_, a), (_, b)| {
                    (a.position - tp).length_squared()
                        .partial_cmp(&(b.position - tp).length_squared())
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            if let Some((_, sv)) = best {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.sculpt_mask = sv.sculpt_mask;
                }
            }
        }
    }

    /// Snap each target vertex to the nearest point on the source mesh surface
    /// (triangle-level, not just nearest vertex). `strength` ∈ [0, 1].
    pub fn snap_to_surface(&mut self, source: &Mesh, search_radius: f32, strength: f32) {
        let strength = strength.clamp(0.0, 1.0);
        let tris = source.triangle_soup_with_normals();
        let r2 = search_radius * search_radius;

        let target_keys: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in target_keys {
            let Some(tv) = self.vertices.get(vk) else { continue };
            let tp = tv.position;
            let mask_resist = tv.sculpt_mask;

            let best: Option<Vec3> = tris.iter().filter_map(|&(a, b, c, _n)| {
                let closest = closest_point_on_triangle(tp, a, b, c);
                let d2 = (closest - tp).length_squared();
                if d2 < r2 { Some(closest) } else { None }
            }).min_by(|&x, &y| {
                (x - tp).length_squared()
                    .partial_cmp(&(y - tp).length_squared())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            if let Some(target_pos) = best {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.position += (target_pos - v.position) * strength * (1.0 - mask_resist);
                }
            }
        }
        self.update_normals();
    }

    // ─── Internal ────────────────────────────────────────────────────────────

    fn triangle_soup_with_normals(&self) -> Vec<(Vec3, Vec3, Vec3, Vec3)> {
        let mut tris = Vec::new();
        for face in self.faces.values() {
            let fn_ = face.normal;
            let Some(he0) = self.half_edges.get(face.half_edge) else { continue };
            let Some(v0) = self.vertices.get(he0.origin).map(|v| v.position) else { continue };
            let mut hek = he0.next;
            loop {
                let Some(he) = self.half_edges.get(hek) else { break };
                let Some(v1) = self.vertices.get(he.origin).map(|v| v.position) else { break };
                let Some(v2) = self.vertices.get(he.target).map(|v| v.position) else { break };
                if v1 != v0 && v2 != v0 { tris.push((v0, v1, v2, fn_)); }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
        }
        tris
    }
}

// ─── Closest point on triangle ───────────────────────────────────────────────

fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 { return a; }

    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 { return b; }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 { return c; }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return a + ab * v;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return a + ac * w;
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return b + (c - b) * w;
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    a + ab * v + ac * w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_project_detail_from_runs() {
        let source = Primitives::create_uv_sphere(1.2, 8, 8);
        let mut target = Primitives::create_uv_sphere(1.0, 6, 6);
        target.update_normals();
        let orig: Vec<_> = target.vertices.values().map(|v| v.position).collect();
        target.project_detail_from(&source, 1.0, 0.5);
        let moved = target.vertices.values().zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-5);
        assert!(moved, "projecting from larger sphere should move vertices");
    }

    #[test]
    fn test_transfer_vertex_colors() {
        let mut source = Primitives::create_uv_sphere(1.0, 6, 6);
        for v in source.vertices.values_mut() { v.color = [1.0, 0.0, 0.0, 1.0]; }
        let mut target = Primitives::create_uv_sphere(1.0, 6, 6);
        target.transfer_vertex_colors(&source, 0.5);
        let any_red = target.vertices.values().any(|v| v.color[0] > 0.5);
        assert!(any_red, "colours should be transferred");
    }

    #[test]
    fn test_snap_to_surface_runs() {
        let source = Primitives::create_uv_sphere(1.0, 8, 8);
        let mut target = Primitives::create_uv_sphere(1.1, 6, 6);
        target.update_normals();
        target.snap_to_surface(&source, 0.5, 0.5);
        assert!(target.vertices.len() > 0);
    }

    #[test]
    fn test_closest_point_on_triangle_corner() {
        let a = Vec3::new(0.0, 0.0, 0.0);
        let b = Vec3::new(1.0, 0.0, 0.0);
        let c = Vec3::new(0.0, 1.0, 0.0);
        // Point at (2,0,0) — nearest should be vertex b.
        let cp = closest_point_on_triangle(Vec3::new(2.0, 0.0, 0.0), a, b, c);
        assert!((cp - b).length() < 1e-5, "nearest to (2,0,0) should be b=(1,0,0)");
    }
}
