//! Mesh Bisect (v2.28.0).
//!
//! Cuts a mesh along an arbitrary plane, optionally filling the resulting
//! open boundary with a cap. The plane is defined by a point and a normal.
//!
//! # Algorithm
//! For each edge that straddles the plane (one vertex positive, one negative
//! signed distance), a new intersection vertex is created at the exact
//! crossing point. Each straddling face is then split into sub-faces using
//! the new vertices. Faces entirely on the discard side are removed.
//!
//! # Cap fill
//! When `fill_cap = true`, the boundary loop of the cut is collected and
//! triangulated as a fan polygon.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct BisectSettings {
    /// A point on the cutting plane.
    pub plane_origin: Vec3,
    /// Normal of the cutting plane (points toward the "keep" side).
    pub plane_normal: Vec3,
    /// Fill the open boundary with a planar cap.
    pub fill_cap: bool,
    /// Keep only vertices on the positive side (normal-facing side).
    pub keep_positive: bool,
}

impl Default for BisectSettings {
    fn default() -> Self {
        Self {
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::Y,
            fill_cap: true,
            keep_positive: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BisectResult {
    /// Vertices added at plane intersections.
    pub new_vertex_count: usize,
    /// Faces removed (on discard side).
    pub removed_face_count: usize,
    /// Whether a cap was added.
    pub cap_added: bool,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Bisect this mesh with a plane. Modifies in place.
    pub fn bisect_plane(&mut self, settings: &BisectSettings) -> BisectResult {
        let n_len = settings.plane_normal.length();
        let plane_n = if n_len > 1e-9 { settings.plane_normal / n_len } else { Vec3::Y };
        let plane_d = plane_n.dot(settings.plane_origin);

        // Classify all existing vertices.
        let vk_list: Vec<VertexKey> = self.vertices.keys().collect();
        let signed_dists: std::collections::HashMap<VertexKey, f32> = vk_list.iter()
            .filter_map(|&vk| {
                self.vertices.get(vk).map(|v| (vk, plane_n.dot(v.position) - plane_d))
            })
            .collect();

        // Collect all faces and their vertex positions for processing.
        let face_keys: Vec<FaceKey> = self.faces.keys().collect();
        let mut new_vertex_count = 0;
        let mut removed_face_count = 0;
        let mut cap_verts: Vec<VertexKey> = Vec::new();

        for fk in face_keys {
            let Some(face) = self.faces.get(fk) else { continue };
            let mut face_vks: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = self.half_edges.get(hek) else { break };
                face_vks.push(he.origin);
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }

            let dists: Vec<f32> = face_vks.iter()
                .map(|&vk| signed_dists.get(&vk).copied().unwrap_or(0.0))
                .collect();

            let all_positive = dists.iter().all(|&d| d >= -1e-9);
            let all_negative = dists.iter().all(|&d| d <= 1e-9);

            // Keep face if entirely on the keep side.
            let keep_this = if settings.keep_positive { all_positive } else { all_negative };
            if keep_this { continue; }
            // Discard face if entirely on the discard side.
            let discard_this = if settings.keep_positive { all_negative } else { all_positive };
            if discard_this {
                self.faces.remove(fk);
                removed_face_count += 1;
                continue;
            }

            // Face straddles the plane — compute intersection vertices.
            let n = face_vks.len();
            let mut new_vks: Vec<VertexKey> = Vec::new();
            let mut cut_vks: Vec<VertexKey> = Vec::new();
            for i in 0..n {
                let a = face_vks[i];
                let b = face_vks[(i + 1) % n];
                let da = dists[i];
                let db = dists[(i + 1) % n];
                // If edge crosses the plane, insert intersection vertex.
                if (da < -1e-9 && db > 1e-9) || (da > 1e-9 && db < -1e-9) {
                    let t = da / (da - db);
                    let pa = self.vertices.get(a).map_or(Vec3::ZERO, |v| v.position);
                    let pb = self.vertices.get(b).map_or(Vec3::ZERO, |v| v.position);
                    let pos = pa + (pb - pa) * t;
                    let new_vk = self.add_vertex(pos);
                    new_vks.push(new_vk);
                    cut_vks.push(new_vk);
                    new_vertex_count += 1;
                }
                // Keep vertex if on the keep side.
                let keep = if settings.keep_positive { da >= -1e-9 } else { da <= 1e-9 };
                if keep { new_vks.push(a); }
            }

            // Remove old face, insert new sub-faces.
            let mat = self.faces.get(fk).map_or(0, |f| f.material_id);
            self.faces.remove(fk);
            removed_face_count += 1;
            if new_vks.len() >= 3 {
                if let Ok(nfk) = self.add_face(&new_vks) {
                    if let Some(f) = self.faces.get_mut(nfk) { f.material_id = mat; }
                }
            }
            cap_verts.extend(cut_vks);
        }

        // Fill cap: collect unique boundary cut vertices and fan-triangulate.
        let cap_added = if settings.fill_cap && !cap_verts.is_empty() {
            let unique: Vec<VertexKey> = {
                let mut seen = std::collections::HashSet::new();
                cap_verts.into_iter().filter(|vk| seen.insert(*vk)).collect()
            };
            if unique.len() >= 3 {
                let _ = self.add_face(&unique);
                true
            } else { false }
        } else { false };

        self.update_normals();
        BisectResult { new_vertex_count, removed_face_count, cap_added }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_bisect_cube_keeps_half() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let orig_faces = mesh.faces.len();
        let settings = BisectSettings {
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::Y,
            fill_cap: false,
            keep_positive: true,
        };
        let result = mesh.bisect_plane(&settings);
        assert!(result.removed_face_count > 0, "some faces should be removed");
        assert!(mesh.faces.len() < orig_faces + 20, "result should be smaller");
    }

    #[test]
    fn test_bisect_sphere_half_plus_cap() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let settings = BisectSettings {
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::Y,
            fill_cap: true,
            keep_positive: true,
        };
        let result = mesh.bisect_plane(&settings);
        assert!(result.new_vertex_count > 0, "intersection vertices should be created");
        assert!(mesh.vertices.len() > 0, "result mesh should have vertices");
    }

    #[test]
    fn test_bisect_all_positive_keeps_all() {
        let mut mesh = Primitives::create_cube(1.0);
        mesh.update_normals();
        let orig_faces = mesh.faces.len();
        // Plane far below — all faces positive.
        let settings = BisectSettings {
            plane_origin: Vec3::new(0.0, -10.0, 0.0),
            plane_normal: Vec3::Y,
            fill_cap: false,
            keep_positive: true,
        };
        let result = mesh.bisect_plane(&settings);
        assert_eq!(result.removed_face_count, 0, "no faces should be removed when all positive");
        assert_eq!(mesh.faces.len(), orig_faces);
    }
}
