//! Mesh surface projection operations (v2.8.0).
//!
//! `project_onto` and `shrinkwrap_to` move each vertex of the receiver mesh
//! toward the surface of a `target` mesh. Used for retopology helpers and
//! sculpt detail transfer.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── BVH acceleration (flat list; fine for <100k tris in sculpt use) ─────────

struct Tri {
    a: Vec3,
    b: Vec3,
    c: Vec3,
}

impl Tri {
    fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self { a, b, c }
    }

    /// Returns the closest point on this triangle to `p`.
    fn closest_point(&self, p: Vec3) -> Vec3 {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        let ap = p - self.a;

        let d1 = ab.dot(ap);
        let d2 = ac.dot(ap);
        if d1 <= 0.0 && d2 <= 0.0 {
            return self.a;
        }

        let bp = p - self.b;
        let d3 = ab.dot(bp);
        let d4 = ac.dot(bp);
        if d3 >= 0.0 && d4 <= d3 {
            return self.b;
        }

        let vc = d1 * d4 - d3 * d2;
        if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            let v = d1 / (d1 - d3);
            return self.a + ab * v;
        }

        let cp = p - self.c;
        let d5 = ab.dot(cp);
        let d6 = ac.dot(cp);
        if d6 >= 0.0 && d5 <= d6 {
            return self.c;
        }

        let vb = d5 * d2 - d1 * d6;
        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            let w = d2 / (d2 - d6);
            return self.a + ac * w;
        }

        let va = d3 * d6 - d5 * d4;
        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
            return self.b + (self.c - self.b) * w;
        }

        let denom = 1.0 / (va + vb + vc);
        let v = vb * denom;
        let w = vc * denom;
        self.a + ab * v + ac * w
    }

    /// Ray–triangle intersection (Möller–Trumbore). Returns t > 0 on hit.
    fn ray_intersect(&self, origin: Vec3, dir: Vec3) -> Option<f32> {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        let h = dir.cross(ac);
        let det = ab.dot(h);
        if det.abs() < 1e-10 {
            return None;
        }
        let inv = 1.0 / det;
        let s = origin - self.a;
        let u = s.dot(h) * inv;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = s.cross(ab);
        let v = dir.dot(q) * inv;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = ac.dot(q) * inv;
        if t > 1e-6 { Some(t) } else { None }
    }
}

fn build_tris(target: &Mesh) -> Vec<Tri> {
    let mut tris = Vec::new();
    for face in target.faces.values() {
        // Walk the face loop collecting vertex positions.
        let mut pos: Vec<Vec3> = Vec::new();
        let mut he_key = face.half_edge;
        for _ in 0..32 {
            if let Some(he) = target.half_edges.get(he_key) {
                if let Some(v) = target.vertices.get(he.origin) {
                    pos.push(v.position);
                }
                let next = he.next;
                if next == face.half_edge {
                    break;
                }
                he_key = next;
            } else {
                break;
            }
        }
        // Fan triangulation.
        for i in 1..pos.len().saturating_sub(1) {
            tris.push(Tri::new(pos[0], pos[i], pos[i + 1]));
        }
    }
    tris
}

fn nearest_on_tris(tris: &[Tri], p: Vec3) -> Vec3 {
    tris.iter()
        .map(|tri| tri.closest_point(p))
        .min_by(|a, b| {
            let da = (*a - p).length_squared();
            let db = (*b - p).length_squared();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(p)
}

impl Mesh {
    /// Shrinkwrap: moves each vertex to the nearest point on `target`'s surface.
    /// Returns the number of vertices that were successfully projected.
    pub fn shrinkwrap_to(&mut self, target: &Mesh) -> usize {
        let tris = build_tris(target);
        if tris.is_empty() {
            return 0;
        }

        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let updates: Vec<(VertexKey, Vec3)> = keys
            .iter()
            .filter_map(|&vk| {
                let p = self.vertices.get(vk)?.position;
                let nearest = nearest_on_tris(&tris, p);
                Some((vk, nearest))
            })
            .collect();

        let count = updates.len();
        for (vk, pos) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
        self.update_normals();
        count
    }

    /// Ray-project: moves each vertex along its normal until it hits `target`.
    /// Vertices with no intersection are not moved. Returns the hit count.
    pub fn project_onto(&mut self, target: &Mesh) -> usize {
        let tris = build_tris(target);
        if tris.is_empty() {
            return 0;
        }

        let keys: Vec<VertexKey> = self.vertices.keys().collect();
        let updates: Vec<(VertexKey, Vec3)> = keys
            .iter()
            .filter_map(|&vk| {
                let v = self.vertices.get(vk)?;
                let origin = v.position;
                let dir = v.normal;
                // Find nearest positive-t intersection.
                let hit_t = tris
                    .iter()
                    .filter_map(|tri| tri.ray_intersect(origin, dir))
                    .fold(f32::MAX, f32::min);
                if hit_t < f32::MAX {
                    Some((vk, origin + dir * hit_t))
                } else {
                    // Try reverse direction.
                    let hit_t_rev = tris
                        .iter()
                        .filter_map(|tri| tri.ray_intersect(origin, -dir))
                        .fold(f32::MAX, f32::min);
                    if hit_t_rev < f32::MAX {
                        Some((vk, origin - dir * hit_t_rev))
                    } else {
                        None
                    }
                }
            })
            .collect();

        let count = updates.len();
        for (vk, pos) in updates {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = pos;
            }
        }
        self.update_normals();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_shrinkwrap_moves_vertices() {
        // A small cube shrinkwrapped to a larger sphere should move outward.
        let sphere = Primitives::create_uv_sphere(2.0, 12, 12);
        let mut cube = Primitives::create_cube(0.5);
        let before_max = cube
            .vertices
            .values()
            .map(|v| v.position.length())
            .fold(0.0_f32, f32::max);
        cube.shrinkwrap_to(&sphere);
        let after_max = cube
            .vertices
            .values()
            .map(|v| v.position.length())
            .fold(0.0_f32, f32::max);
        assert!(after_max > before_max, "shrinkwrap should move vertices toward sphere surface");
    }

    #[test]
    fn test_project_onto_hits_target() {
        let target = Primitives::create_uv_sphere(1.5, 16, 16);
        let mut source = Primitives::create_uv_sphere(0.8, 8, 8);
        source.update_normals();
        let hits = source.project_onto(&target);
        // On a sphere shooting outward, most normals should hit the larger sphere.
        assert!(hits > source.vertices.len() / 2);
    }
}
