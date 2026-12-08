//! Fast flat AABB Bounding Volume Hierarchy (`MeshBvh`) for O(log F) mesh raycasting
//! and high-poly `ShrinkwrapModifier` projection.

use core_math::{Aabb, Ray, Vec3};

use crate::mesh::{FaceKey, Mesh};

#[derive(Debug, Clone, Copy)]
struct BvhTri {
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    normal: Vec3,
    face_key: FaceKey,
    centroid: Vec3,
    aabb: Aabb,
}

#[derive(Debug, Clone, Copy)]
struct BvhNode {
    aabb: Aabb,
    /// When `count > 0`, leaf starting at `left_or_start` with `count` triangles.
    /// When `count == 0`, internal node with children `left_or_start` and `left_or_start + 1`.
    left_or_start: u32,
    count: u32,
}

/// Flat AABB BVH over a `Mesh`'s triangulated faces for fast local-space ray queries.
#[derive(Debug, Clone)]
pub struct MeshBvh {
    nodes: Vec<BvhNode>,
    tris: Vec<BvhTri>,
}

impl MeshBvh {
    /// Builds a `MeshBvh` from a Half-Edge `Mesh`.
    #[must_use]
    pub fn build(mesh: &Mesh) -> Self {
        let mut tris = Vec::with_capacity(mesh.faces.len());
        for (fk, face) in &mesh.faces {
            let v_keys = mesh.face_vertices(fk);
            if v_keys.len() < 3 {
                continue;
            }
            let p0 = mesh.vertices[v_keys[0]].position;
            for i in 1..(v_keys.len() - 1) {
                let p1 = mesh.vertices[v_keys[i]].position;
                let p2 = mesh.vertices[v_keys[i + 1]].position;
                let mut aabb = Aabb::EMPTY;
                aabb.extend_point(p0);
                aabb.extend_point(p1);
                aabb.extend_point(p2);
                let normal = if face.normal.length_squared() > 1e-6 {
                    face.normal
                } else {
                    (p1 - p0).cross(p2 - p0).normalize_or_zero()
                };
                tris.push(BvhTri {
                    v0: p0,
                    v1: p1,
                    v2: p2,
                    normal,
                    face_key: fk,
                    centroid: (p0 + p1 + p2) * (1.0 / 3.0),
                    aabb,
                });
            }
        }

        let mut bvh = Self {
            nodes: Vec::with_capacity(tris.len().saturating_mul(2).max(1)),
            tris,
        };
        if !bvh.tris.is_empty() {
            let count = bvh.tris.len();
            bvh.nodes.push(BvhNode {
                aabb: Aabb::EMPTY,
                left_or_start: 0,
                count: 0,
            });
            bvh.build_recursive(0, 0, count);
        }
        bvh
    }

    fn build_recursive(&mut self, node_idx: usize, start: usize, end: usize) {
        let mut bounds = Aabb::EMPTY;
        for tri in &self.tris[start..end] {
            bounds.extend_point(tri.aabb.min);
            bounds.extend_point(tri.aabb.max);
        }
        let count = end - start;
        if count <= 8 {
            self.nodes[node_idx] = BvhNode {
                aabb: bounds,
                left_or_start: start as u32,
                count: count as u32,
            };
            return;
        }

        let ext = bounds.extents();
        let axis = if ext.x >= ext.y && ext.x >= ext.z {
            0
        } else if ext.y >= ext.z {
            1
        } else {
            2
        };

        let mid = start + count / 2;
        self.tris[start..end].select_nth_unstable_by(mid - start, |a, b| {
            let ca = a.centroid[axis];
            let cb = b.centroid[axis];
            ca.total_cmp(&cb)
        });

        let left_idx = self.nodes.len();
        self.nodes.push(BvhNode {
            aabb: Aabb::EMPTY,
            left_or_start: 0,
            count: 0,
        });
        self.nodes.push(BvhNode {
            aabb: Aabb::EMPTY,
            left_or_start: 0,
            count: 0,
        });
        self.nodes[node_idx] = BvhNode {
            aabb: bounds,
            left_or_start: left_idx as u32,
            count: 0,
        };

        self.build_recursive(left_idx, start, mid);
        self.build_recursive(left_idx + 1, mid, end);
    }

    /// Intersects a local-space ray against the BVH, returning `(t, normal, face_key)`.
    #[must_use]
    pub fn raycast_local(
        &self,
        local_origin: Vec3,
        local_dir: Vec3,
        cull_backfaces: bool,
    ) -> Option<(f32, Vec3, FaceKey)> {
        if self.nodes.is_empty() {
            return None;
        }
        let ray = Ray::new(local_origin, local_dir);
        let mut stack = [0usize; 64];
        let mut sp = 1usize;
        let mut best_t = f32::INFINITY;
        let mut best_hit: Option<(f32, Vec3, FaceKey)> = None;

        while sp > 0 {
            sp -= 1;
            let node = self.nodes[stack[sp]];
            if let Some((t_min, _)) = node.aabb.intersects_ray(&ray) {
                if t_min > best_t {
                    continue;
                }
            } else {
                continue;
            }

            if node.count > 0 {
                let start = node.left_or_start as usize;
                let end = start + node.count as usize;
                for tri in &self.tris[start..end] {
                    if cull_backfaces && tri.normal.dot(local_dir) >= 0.0 {
                        continue;
                    }
                    if let Some(t) = ray_tri(local_origin, local_dir, tri.v0, tri.v1, tri.v2) {
                        if t < best_t {
                            best_t = t;
                            best_hit = Some((t, tri.normal, tri.face_key));
                        }
                    }
                }
            } else if sp + 2 <= stack.len() {
                let left = node.left_or_start as usize;
                stack[sp] = left;
                stack[sp + 1] = left + 1;
                sp += 2;
            }
        }
        best_hit
    }

    /// Finds the closest point on the triangulated mesh in local space using
    /// AABB distance-squared pruning, returning `(closest_point, normal, distance)`.
    #[must_use]
    pub fn closest_point_local(&self, p: Vec3) -> Option<(Vec3, Vec3, f32)> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut stack = [0usize; 64];
        let mut sp = 1usize;
        let mut best_dist_sq = f32::INFINITY;
        let mut best_hit: Option<(Vec3, Vec3)> = None;

        while sp > 0 {
            sp -= 1;
            let node = self.nodes[stack[sp]];
            if aabb_dist_sq(node.aabb, p) > best_dist_sq {
                continue;
            }
            if node.count > 0 {
                let start = node.left_or_start as usize;
                let end = start + node.count as usize;
                for tri in &self.tris[start..end] {
                    let cp = closest_point_on_tri(p, tri.v0, tri.v1, tri.v2);
                    let d_sq = (p - cp).length_squared();
                    if d_sq < best_dist_sq {
                        best_dist_sq = d_sq;
                        best_hit = Some((cp, tri.normal));
                    }
                }
            } else if sp + 2 <= stack.len() {
                let left = node.left_or_start as usize;
                let right = left + 1;
                let dl = aabb_dist_sq(self.nodes[left].aabb, p);
                let dr = aabb_dist_sq(self.nodes[right].aabb, p);
                if dl < dr {
                    stack[sp] = right;
                    stack[sp + 1] = left;
                } else {
                    stack[sp] = left;
                    stack[sp + 1] = right;
                }
                sp += 2;
            }
        }

        best_hit.map(|(cp, n)| (cp, n, best_dist_sq.sqrt()))
    }
}

fn aabb_dist_sq(aabb: Aabb, p: Vec3) -> f32 {
    let cx = p.x.clamp(aabb.min.x, aabb.max.x);
    let cy = p.y.clamp(aabb.min.y, aabb.max.y);
    let cz = p.z.clamp(aabb.min.z, aabb.max.z);
    let dx = p.x - cx;
    let dy = p.y - cy;
    let dz = p.z - cz;
    dx * dx + dy * dy + dz * dz
}

fn closest_point_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;

    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }

    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return a + ab * v;
    }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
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

fn ray_tri(origin: Vec3, dir: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let h = dir.cross(e2);
    let a = e1.dot(h);
    if a.abs() < 1e-7 {
        return None;
    }
    let f = 1.0 / a;
    let s = origin - v0;
    let u = f * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = f * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * e2.dot(q);
    (t > 1e-5).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_mesh_bvh_when_ray_hits_sphere_should_match_linear_raycast() {
        let sphere = Primitives::create_uv_sphere(1.5, 24, 24);
        let bvh = MeshBvh::build(&sphere);
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let bvh_hit = bvh.raycast_local(ray.origin, ray.direction, false);
        let lin_hit = sphere.raycast(&ray, &core_math::Mat4::IDENTITY);
        let (t_bvh, _, fk_bvh) = bvh_hit.expect("bvh hit");
        let lin = lin_hit.expect("linear hit");
        assert!((t_bvh - lin.distance).abs() < 1e-3);
        assert_eq!(fk_bvh, lin.face_key);
    }
}
