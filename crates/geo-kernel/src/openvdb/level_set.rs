//! Narrow-Band Level Set Signed Distance Field (SDF) Voxelization.

use super::grid::VdbGrid;
use crate::mesh::Mesh;
use core_math::Vec3;

/// Configuration for narrow-band level-set conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelSetConfig {
    /// Spatial width of a cubic voxel in world units.
    pub voxel_size: f32,
    /// Narrow band half-width in voxel units (typically 3.0).
    pub half_width_voxels: f32,
}

impl Default for LevelSetConfig {
    fn default() -> Self {
        Self {
            voxel_size: 0.1,
            half_width_voxels: 3.0,
        }
    }
}

/// Converts a 2-manifold polygonal mesh into a sparse narrow-band level-set VdbGrid.
pub fn mesh_to_level_set(mesh: &Mesh, config: LevelSetConfig) -> VdbGrid {
    let vs = config.voxel_size.max(0.001);
    let half_band = config.half_width_voxels * vs;
    let mut grid = VdbGrid::new_level_set("MeshLevelSet", vs, config.half_width_voxels);

    if mesh.faces.is_empty() {
        return grid;
    }

    // Extract all triangles from the mesh
    let mut triangles = Vec::new();
    for (_, f) in &mesh.faces {
        let mut curr = f.half_edge;
        let first = curr;
        let mut face_verts = Vec::new();
        loop {
            let he = &mesh.half_edges[curr];
            face_verts.push(mesh.vertices[he.origin].position);
            curr = he.next;
            if curr == first {
                break;
            }
        }

        // Fan triangulate polygon
        for i in 1..face_verts.len().saturating_sub(1) {
            triangles.push((face_verts[0], face_verts[i], face_verts[i + 1]));
        }
    }

    // For each triangle, compute its bounding box expanded by half_band and evaluate voxels
    for &(a, b, c) in &triangles {
        let tri_min = a.min(b).min(c) - Vec3::splat(half_band);
        let tri_max = a.max(b).max(c) + Vec3::splat(half_band);

        let g_min_x = (tri_min.x / vs).floor() as i32;
        let g_min_y = (tri_min.y / vs).floor() as i32;
        let g_min_z = (tri_min.z / vs).floor() as i32;

        let g_max_x = (tri_max.x / vs).ceil() as i32;
        let g_max_y = (tri_max.y / vs).ceil() as i32;
        let g_max_z = (tri_max.z / vs).ceil() as i32;

        let tri_normal = (b - a).cross(c - a).normalize_or_zero();

        for gx in g_min_x..=g_max_x {
            for gy in g_min_y..=g_max_y {
                for gz in g_min_z..=g_max_z {
                    let p = Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                    let (dist_sq, closest_pt) = point_triangle_dist_sq(p, a, b, c);
                    let dist = dist_sq.sqrt();

                    if dist <= half_band {
                        // Sign determination: outward normal dot vector
                        let to_point = p - closest_pt;
                        let sign = if to_point.dot(tri_normal) < 0.0 {
                            -1.0
                        } else {
                            1.0
                        };
                        let signed_dist = sign * dist;

                        let prev_val = grid.get_grid_voxel(gx, gy, gz);
                        // Update with minimal absolute distance
                        if prev_val == grid.background_value || signed_dist.abs() < prev_val.abs() {
                            grid.set_grid_voxel(gx, gy, gz, signed_dist);
                        }
                    }
                }
            }
        }
    }

    grid
}

/// Creates a narrow-band level-set VdbGrid representing an analytical sphere.
pub fn create_level_set_sphere(
    center: Vec3,
    radius: f32,
    voxel_size: f32,
    half_width_voxels: f32,
) -> VdbGrid {
    let vs = voxel_size.max(0.001);
    let half_band = half_width_voxels * vs;
    let mut grid = VdbGrid::new_level_set("SphereLevelSet", vs, half_width_voxels);

    let min_pos = center - Vec3::splat(radius + half_band);
    let max_pos = center + Vec3::splat(radius + half_band);

    let g_min_x = (min_pos.x / vs).floor() as i32;
    let g_min_y = (min_pos.y / vs).floor() as i32;
    let g_min_z = (min_pos.z / vs).floor() as i32;

    let g_max_x = (max_pos.x / vs).ceil() as i32;
    let g_max_y = (max_pos.y / vs).ceil() as i32;
    let g_max_z = (max_pos.z / vs).ceil() as i32;

    for gx in g_min_x..=g_max_x {
        for gy in g_min_y..=g_max_y {
            for gz in g_min_z..=g_max_z {
                let p = Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                let d = (p - center).length() - radius;
                if d <= half_band {
                    let clamped = d.clamp(-half_band, half_band);
                    grid.set_grid_voxel(gx, gy, gz, clamped);
                }
            }
        }
    }

    grid
}

/// Creates a narrow-band level-set VdbGrid representing an axis-aligned box.
pub fn create_level_set_box(
    center: Vec3,
    half_extents: Vec3,
    voxel_size: f32,
    half_width_voxels: f32,
) -> VdbGrid {
    let vs = voxel_size.max(0.001);
    let half_band = half_width_voxels * vs;
    let mut grid = VdbGrid::new_level_set("BoxLevelSet", vs, half_width_voxels);

    let min_pos = center - half_extents - Vec3::splat(half_band);
    let max_pos = center + half_extents + Vec3::splat(half_band);

    let g_min_x = (min_pos.x / vs).floor() as i32;
    let g_min_y = (min_pos.y / vs).floor() as i32;
    let g_min_z = (min_pos.z / vs).floor() as i32;

    let g_max_x = (max_pos.x / vs).ceil() as i32;
    let g_max_y = (max_pos.y / vs).ceil() as i32;
    let g_max_z = (max_pos.z / vs).ceil() as i32;

    for gx in g_min_x..=g_max_x {
        for gy in g_min_y..=g_max_y {
            for gz in g_min_z..=g_max_z {
                let p = Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                let q = (p - center).abs() - half_extents;
                let d = q.max(Vec3::ZERO).length() + q.x.max(q.y).max(q.z).min(0.0);
                if d <= half_band {
                    let clamped = d.clamp(-half_band, half_band);
                    grid.set_grid_voxel(gx, gy, gz, clamped);
                }
            }
        }
    }

    grid
}

fn build_analytical_level_set<F: Fn(Vec3) -> f32>(
    name: &str,
    min_pos: Vec3,
    max_pos: Vec3,
    voxel_size: f32,
    half_width_voxels: f32,
    sdf_fn: F,
) -> VdbGrid {
    let vs = voxel_size.max(0.001);
    let half_band = half_width_voxels * vs;
    let mut grid = VdbGrid::new_level_set(name, vs, half_width_voxels);

    let lo = min_pos - Vec3::splat(half_band);
    let hi = max_pos + Vec3::splat(half_band);
    let (gx0, gy0, gz0) = (
        (lo.x / vs).floor() as i32,
        (lo.y / vs).floor() as i32,
        (lo.z / vs).floor() as i32,
    );
    let (gx1, gy1, gz1) = (
        (hi.x / vs).ceil() as i32,
        (hi.y / vs).ceil() as i32,
        (hi.z / vs).ceil() as i32,
    );

    for gx in gx0..=gx1 {
        for gy in gy0..=gy1 {
            for gz in gz0..=gz1 {
                let p = Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                let d = sdf_fn(p);
                if d <= half_band {
                    grid.set_grid_voxel(gx, gy, gz, d.clamp(-half_band, half_band));
                }
            }
        }
    }
    grid
}

/// Creates a narrow-band level-set VdbGrid representing an analytical capsule between `a` and `b`.
pub fn create_level_set_capsule(
    a: Vec3,
    b: Vec3,
    radius: f32,
    voxel_size: f32,
    half_width_voxels: f32,
) -> VdbGrid {
    let ab = b - a;
    let ab_len_sq = ab.length_squared();
    let r = radius.max(0.001);
    build_analytical_level_set(
        "CapsuleLevelSet",
        a.min(b) - Vec3::splat(r),
        a.max(b) + Vec3::splat(r),
        voxel_size,
        half_width_voxels,
        |p| {
            let t = if ab_len_sq > 1e-8 {
                ((p - a).dot(ab) / ab_len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (p - (a + ab * t)).length() - r
        },
    )
}

/// Creates a narrow-band level-set VdbGrid representing an analytical torus in the XZ plane.
pub fn create_level_set_torus(
    center: Vec3,
    major_radius: f32,
    minor_radius: f32,
    voxel_size: f32,
    half_width_voxels: f32,
) -> VdbGrid {
    let maj = major_radius.max(0.01);
    let min_r = minor_radius.max(0.005);
    let extent = Vec3::new(maj + min_r, min_r, maj + min_r);
    build_analytical_level_set(
        "TorusLevelSet",
        center - extent,
        center + extent,
        voxel_size,
        half_width_voxels,
        |p| {
            let rel = p - center;
            let qx = (rel.x * rel.x + rel.z * rel.z).sqrt() - maj;
            (qx * qx + rel.y * rel.y).sqrt() - min_r
        },
    )
}

/// Computes squared distance and closest point from point P to triangle (A, B, C).
fn point_triangle_dist_sq(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (f32, Vec3) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;

    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return ((p - a).length_squared(), a);
    }

    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return ((p - b).length_squared(), b);
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        let pt = a + ab * v;
        return ((p - pt).length_squared(), pt);
    }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return ((p - c).length_squared(), c);
    }

    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        let pt = a + ac * w;
        return ((p - pt).length_squared(), pt);
    }

    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let pt = b + (c - b) * w;
        return ((p - pt).length_squared(), pt);
    }

    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let pt = a + ab * v + ac * w;
    ((p - pt).length_squared(), pt)
}
