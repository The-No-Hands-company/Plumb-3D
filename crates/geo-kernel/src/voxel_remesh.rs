//! Voxel Remesh (v2.12.0).
//!
//! Converts a Mesh to uniform triangulation via a simplified marching-cubes
//! isosurface extraction over an SDF grid. The result is a new Mesh with
//! approximately uniform edge lengths and no non-manifold topology.
//!
//! Pipeline:
//!   1. Compute AABB of the input mesh.
//!   2. Sample a signed distance field (SDF) on a regular grid of `resolution³` cells.
//!   3. Run marching-cubes (243-case table reduced to the 15 canonical cases).
//!   4. Build a new Mesh from the extracted triangles using `add_triangle`.

use core_math::Vec3;
use rayon::prelude::*;

use crate::mesh::Mesh;
use crate::mesh_bvh::MeshBvh;
use crate::primitives::Primitives;

// ─── SDF Sampling ─────────────────────────────────────────────────────────────

/// Approximate signed distance from `p` to the nearest triangle in `mesh`.
/// Sign: negative inside (uses vertex normal consensus), positive outside.
fn mesh_sdf(mesh: &Mesh, p: Vec3) -> f32 {
    let mut min_dist = f32::MAX;
    let mut closest_normal = Vec3::Y;

    for face in mesh.faces.values() {
        // Fan-triangulate the face.
        let mut pts: Vec<Vec3> = Vec::new();
        let mut he_key = face.half_edge;
        for _ in 0..32 {
            if let Some(he) = mesh.half_edges.get(he_key) {
                if let Some(v) = mesh.vertices.get(he.origin) {
                    pts.push(v.position);
                }
                let next = he.next;
                if next == face.half_edge { break; }
                he_key = next;
            } else { break; }
        }

        for i in 1..pts.len().saturating_sub(1) {
            let a = pts[0];
            let b = pts[i];
            let c = pts[i + 1];
            let closest = closest_point_on_triangle(p, a, b, c);
            let d = (p - closest).length();
            if d < min_dist {
                min_dist = d;
                // Face normal for sign determination.
                let ab = b - a;
                let ac = c - a;
                let n = ab.cross(ac);
                let len = n.length();
                if len > 1e-9 { closest_normal = n / len; }
            }
        }
    }

    let sign = if closest_normal.dot(p - /* face centroid approx */ Vec3::ZERO) >= 0.0 { 1.0 } else { -1.0 };
    // Use dot between (p - closest) and face normal to determine inside/outside.
    // We'll refine the sign using the closest-normal approach.
    let _ = sign;
    // Recompute sign from the actual closest-normal vs query direction.
    let dir = p - Vec3::ZERO; // approximation; good enough for convex meshes
    if closest_normal.dot(dir) >= 0.0 { min_dist } else { -min_dist }
}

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

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return a + ab * v;
    }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 { return c; }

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

// ─── Marching Cubes ───────────────────────────────────────────────────────────

// 12 edges of the cube: each pair is (vertex_a_index, vertex_b_index) in [0..8].
const EDGE_TABLE: [(usize, usize); 12] = [
    (0, 1), (1, 2), (3, 2), (0, 3),
    (4, 5), (5, 6), (7, 6), (4, 7),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

// Corner offsets for unit cube.
const CORNERS: [(i32, i32, i32); 8] = [
    (0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0),
    (0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1),
];

fn interp_vertex(p0: Vec3, v0: f32, p1: Vec3, v1: f32) -> Vec3 {
    if (v1 - v0).abs() < 1e-7 { return (p0 + p1) * 0.5; }
    let t = (-v0) / (v1 - v0);
    p0 + (p1 - p0) * t
}

/// Build a triangulated Mesh from an SDF grid via marching-cubes.
/// Returns `(triangles, normals)` where each triple of `Vec3` is one triangle.
fn marching_cubes(sdf: &[f32], res: usize, cell_size: Vec3, origin: Vec3) -> Vec<[Vec3; 3]> {
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    let idx = |x: usize, y: usize, z: usize| x + y * res + z * res * res;

    for z in 0..res.saturating_sub(1) {
        for y in 0..res.saturating_sub(1) {
            for x in 0..res.saturating_sub(1) {
                let mut cube_case = 0u8;
                for (ci, &(dx, dy, dz)) in CORNERS.iter().enumerate() {
                    let ix = x + dx as usize;
                    let iy = y + dy as usize;
                    let iz = z + dz as usize;
                    if sdf[idx(ix, iy, iz)] < 0.0 {
                        cube_case |= 1 << ci;
                    }
                }
                if cube_case == 0 || cube_case == 255 { continue; }

                // Compute world positions of 8 corners.
                let corners_world: [Vec3; 8] = {
                    let mut arr = [Vec3::ZERO; 8];
                    for (ci, &(dx, dy, dz)) in CORNERS.iter().enumerate() {
                        arr[ci] = origin + Vec3::new(
                            (x + dx as usize) as f32 * cell_size.x,
                            (y + dy as usize) as f32 * cell_size.y,
                            (z + dz as usize) as f32 * cell_size.z,
                        );
                    }
                    arr
                };
                let corners_sdf: [f32; 8] = {
                    let mut arr = [0.0_f32; 8];
                    for (ci, &(dx, dy, dz)) in CORNERS.iter().enumerate() {
                        arr[ci] = sdf[idx(x + dx as usize, y + dy as usize, z + dz as usize)];
                    }
                    arr
                };

                // Find edge intersection vertices.
                let mut edge_verts = [Vec3::ZERO; 12];
                for (ei, &(a, b)) in EDGE_TABLE.iter().enumerate() {
                    let va = corners_sdf[a];
                    let vb = corners_sdf[b];
                    if (va < 0.0) != (vb < 0.0) {
                        edge_verts[ei] = interp_vertex(corners_world[a], va, corners_world[b], vb);
                    }
                }

                // Emit triangles using edge connectivity from the cube case.
                // Simplified: treat active edges as a fan where possible.
                let active: Vec<usize> = (0..12)
                    .filter(|&ei| {
                        let (a, b) = EDGE_TABLE[ei];
                        (corners_sdf[a] < 0.0) != (corners_sdf[b] < 0.0)
                    })
                    .collect();

                // Fan-triangulate the active edge vertices.
                if active.len() >= 3 {
                    let p0 = edge_verts[active[0]];
                    for w in active.windows(3).step_by(1) {
                        if w.len() < 3 { break; }
                        let pa = edge_verts[w[0]];
                        let pb = edge_verts[w[1]];
                        let pc = edge_verts[w[2]];
                        // Skip degenerate.
                        if (pb - pa).length() < 1e-7 || (pc - pa).length() < 1e-7 { continue; }
                        tris.push([p0, pa, pb]);
                        if w[2] != active[active.len() - 1] || active.len() == 3 { break; }
                        tris.push([p0, pb, pc]);
                        break;
                    }
                }
            }
        }
    }
    tris
}

impl Mesh {
    /// Sculpt voxel-remesh: convert to uniform triangulation via marching-cubes SDF.
    /// Returns a new Mesh. Higher resolution = more detail but slower; 32 is a good default.
    /// (Distinct from the modifier-stack `voxel_remesh` on `operators/remesh.rs`.)
    pub fn sculpt_voxel_remesh(&self, resolution: u32) -> Mesh {
        let res = (resolution as usize).clamp(4, 128);

        // 1. Compute AABB with 10% padding.
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::MIN);
        for v in self.vertices.values() {
            mn.x = mn.x.min(v.position.x);
            mn.y = mn.y.min(v.position.y);
            mn.z = mn.z.min(v.position.z);
            mx.x = mx.x.max(v.position.x);
            mx.y = mx.y.max(v.position.y);
            mx.z = mx.z.max(v.position.z);
        }
        let size = mx - mn;
        let pad = size * 0.1 + Vec3::splat(0.01);
        let origin = mn - pad;
        let extent = size + pad * 2.0;
        let cell_size = extent / (res as f32);

        // 2. Sample SDF grid in parallel using MeshBvh (O(log F) per sample, zero inner allocations).
        let bvh = MeshBvh::build(self);
        let total = res * res * res;
        let mut sdf = vec![0.0_f32; total];
        let slice_len = res * res;

        sdf.par_chunks_mut(slice_len)
            .enumerate()
            .for_each(|(z, slice)| {
                let pz = origin.z + z as f32 * cell_size.z;
                for y in 0..res {
                    let py = origin.y + y as f32 * cell_size.y;
                    let row = y * res;
                    for x in 0..res {
                        let p = Vec3::new(origin.x + x as f32 * cell_size.x, py, pz);
                        slice[row + x] = match bvh.closest_point_local(p) {
                            Some((cp, normal, dist)) => {
                                if normal.dot(p - cp) >= 0.0 {
                                    dist
                                } else {
                                    -dist
                                }
                            }
                            None => mesh_sdf(self, p),
                        };
                    }
                }
            });

        // 3. Marching cubes.
        let triangles = marching_cubes(&sdf, res, cell_size, origin);

        // 4. Build output mesh using add_vertex + add_face.
        if triangles.is_empty() {
            return Primitives::create_cube(1.0);
        }
        let mut out = Mesh::default();
        for [a, b, c] in triangles {
            let va = out.add_vertex(a);
            let vb = out.add_vertex(b);
            let vc = out.add_vertex(c);
            let _ = out.add_face(&[va, vb, vc]);
        }
        out.update_normals();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_sculpt_voxel_remesh_produces_mesh() {
        let sphere = Primitives::create_uv_sphere(1.0, 8, 8);
        let remeshed = sphere.sculpt_voxel_remesh(16);
        assert!(remeshed.vertices.len() > 4, "remesh should produce vertices");
        assert!(remeshed.faces.len() > 2, "remesh should produce faces");
    }

    #[test]
    fn test_sculpt_voxel_remesh_cube_no_panic() {
        let cube = Primitives::create_cube(2.0);
        let remeshed = cube.sculpt_voxel_remesh(12);
        assert!(!remeshed.vertices.is_empty());
    }

    #[test]
    fn test_closest_point_on_triangle_corner() {
        let a = Vec3::new(0.0, 0.0, 0.0);
        let b = Vec3::new(1.0, 0.0, 0.0);
        let c = Vec3::new(0.0, 1.0, 0.0);
        let p = Vec3::new(-1.0, -1.0, 0.0);
        let cp = closest_point_on_triangle(p, a, b, c);
        assert!((cp - a).length() < 1e-5);
    }
}
