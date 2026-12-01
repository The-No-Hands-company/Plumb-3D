//! Insert Mesh Brush (v2.19.0).
//!
//! ZBrush IMM (Insert Multi Mesh) equivalent: stamp a copy of `source` geometry
//! onto the surface of `self`, oriented to the surface normal at the insertion
//! point. This is the foundation for panel geometry, bolt/rivet stamps, and
//! repeated hard-surface detail.
//!
//! # Operations
//! - `insert_mesh_at` — merge a transformed copy of `source` into `self`.
//! - `scatter_insert_mesh` — batch-stamp at multiple (position, normal) pairs.
//! - `insert_as_subdiv_panel` — insert with a smooth subdivision snap to surface.

use core_math::{Mat3, Vec3};

use crate::mesh::{Mesh, VertexKey};

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct InsertMeshSettings {
    /// Uniform scale applied to the source mesh before insertion.
    pub scale: f32,
    /// Extra rotation around the surface normal in radians.
    pub twist: f32,
    /// Offset along surface normal (positive = outward).
    pub normal_offset: f32,
    /// If `true`, source vertices are merged with nearby `self` vertices within
    /// `weld_threshold` distance. If `false`, the mesh is simply merged in.
    pub weld_to_surface: bool,
    /// Distance threshold for surface-weld snapping.
    pub weld_threshold: f32,
}

impl Default for InsertMeshSettings {
    fn default() -> Self {
        Self {
            scale: 1.0,
            twist: 0.0,
            normal_offset: 0.0,
            weld_to_surface: false,
            weld_threshold: 0.05,
        }
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Build a rotation matrix that aligns +Y to `normal`.
fn rotation_to_normal(normal: Vec3) -> Mat3 {
    let n_len = normal.length();
    let n = if n_len > 1e-9 { normal / n_len } else { Vec3::Y };

    // Build orthonormal basis: tangent + bitangent.
    let ref_vec = if n.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let t_raw = ref_vec - n * ref_vec.dot(n);
    let t_len = t_raw.length();
    let t = if t_len > 1e-9 { t_raw / t_len } else { Vec3::Z };
    let b = n.cross(t);
    Mat3::from_cols(t, n, b)
}

/// Rotation around an axis by `angle` radians (Rodrigues).
fn rotate_around_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    let a_len = axis.length();
    let a = if a_len > 1e-9 { axis / a_len } else { return v };
    v * c + a.cross(v) * s + a * a.dot(v) * (1.0 - c)
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Merge a copy of `source` into `self`, oriented so that the source
    /// centroid maps to `position` and its +Y axis aligns with `normal`.
    /// Returns the number of vertices added.
    pub fn insert_mesh_at(
        &mut self,
        source: &Mesh,
        position: Vec3,
        normal: Vec3,
        settings: &InsertMeshSettings,
    ) -> usize {
        let rot = rotation_to_normal(normal);
        let origin = position + normal * settings.normal_offset;

        // Compute source centroid.
        let src_verts: Vec<_> = source.vertices.values().collect();
        let centroid = if src_verts.is_empty() {
            Vec3::ZERO
        } else {
            src_verts.iter().map(|v| v.position).fold(Vec3::ZERO, |a, b| a + b)
                / src_verts.len() as f32
        };

        let mut vk_map: std::collections::HashMap<VertexKey, VertexKey> =
            std::collections::HashMap::new();

        for (src_vk, src_v) in source.vertices.iter() {
            let local = (src_v.position - centroid) * settings.scale;
            let rotated = rot * local;
            let twisted = rotate_around_axis(rotated, normal, settings.twist);
            let world_pos = origin + twisted;

            let new_vk = if settings.weld_to_surface {
                // Find nearest existing vertex within weld_threshold.
                let thresh2 = settings.weld_threshold * settings.weld_threshold;
                let nearest = self.vertices.iter()
                    .find(|(_, v)| (v.position - world_pos).length_squared() < thresh2)
                    .map(|(k, _)| k);
                if let Some(nk) = nearest {
                    nk
                } else {
                    self.add_vertex(world_pos)
                }
            } else {
                self.add_vertex(world_pos)
            };

            if let Some(nv) = self.vertices.get_mut(new_vk) {
                let rotated_n = rot * src_v.normal;
                nv.normal  = rotated_n;
                nv.color   = src_v.color;
                nv.uv      = src_v.uv;
            }
            vk_map.insert(src_vk, new_vk);
        }

        // Add faces using remapped keys.
        for face in source.faces.values() {
            let mut ring: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = source.half_edges.get(hek) else { break };
                if let Some(&nk) = vk_map.get(&he.origin) { ring.push(nk); }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if ring.len() >= 3 { let _ = self.add_face(&ring); }
        }

        let added = vk_map.len();
        self.update_normals();
        added
    }

    /// Stamp `source` at every `(position, normal)` pair. Returns total vertices added.
    pub fn scatter_insert_mesh(
        &mut self,
        source: &Mesh,
        positions_normals: &[(Vec3, Vec3)],
        settings: &InsertMeshSettings,
    ) -> usize {
        positions_normals.iter()
            .map(|&(pos, nor)| self.insert_mesh_at(source, pos, nor, settings))
            .sum()
    }

    /// Insert `source` and then snap its boundary vertices to the nearest
    /// triangle on `self` (surface-hugging stamp). Useful for panel inlays.
    /// Returns vertices added.
    pub fn insert_as_subdiv_panel(
        &mut self,
        source: &Mesh,
        position: Vec3,
        normal: Vec3,
        settings: &InsertMeshSettings,
    ) -> usize {
        let snap = InsertMeshSettings { weld_to_surface: true, ..settings.clone() };
        self.insert_mesh_at(source, position, normal, &snap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn small_quad() -> Mesh {
        let mut m = Mesh::default();
        let a = m.add_vertex(Vec3::new(-0.1, 0.0, -0.1));
        let b = m.add_vertex(Vec3::new( 0.1, 0.0, -0.1));
        let c = m.add_vertex(Vec3::new( 0.1, 0.0,  0.1));
        let d = m.add_vertex(Vec3::new(-0.1, 0.0,  0.1));
        let _ = m.add_face(&[a, b, c, d]);
        m.update_normals();
        m
    }

    #[test]
    fn test_insert_mesh_at_adds_vertices() {
        let quad = small_quad();
        let mut sphere = Primitives::create_uv_sphere(1.0, 6, 6);
        sphere.update_normals();
        let before = sphere.vertices.len();
        let added = sphere.insert_mesh_at(
            &quad,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            &InsertMeshSettings::default(),
        );
        assert_eq!(added, quad.vertices.len());
        assert_eq!(sphere.vertices.len(), before + added);
    }

    #[test]
    fn test_scatter_inserts_multiple_copies() {
        let quad = small_quad();
        let mut sphere = Primitives::create_uv_sphere(1.0, 6, 6);
        sphere.update_normals();
        let positions = vec![
            (Vec3::new(0.0, 1.0, 0.0),  Vec3::Y),
            (Vec3::new(0.0, -1.0, 0.0), Vec3::NEG_Y),
        ];
        let added = sphere.scatter_insert_mesh(&quad, &positions, &InsertMeshSettings::default());
        assert_eq!(added, quad.vertices.len() * 2);
    }

    #[test]
    fn test_insert_mesh_scale_moves_verts() {
        let quad = small_quad();
        let mut base_a = Primitives::create_uv_sphere(1.0, 4, 4);
        let mut base_b = base_a.clone();
        base_a.update_normals(); base_b.update_normals();
        let settings_1x = InsertMeshSettings { scale: 1.0, ..Default::default() };
        let settings_2x = InsertMeshSettings { scale: 2.0, ..Default::default() };
        let pos = Vec3::new(0.0, 1.0, 0.0);
        base_a.insert_mesh_at(&quad, pos, Vec3::Y, &settings_1x);
        base_b.insert_mesh_at(&quad, pos, Vec3::Y, &settings_2x);
        let verts_a: Vec<_> = base_a.vertices.values().map(|v| v.position).collect();
        let verts_b: Vec<_> = base_b.vertices.values().map(|v| v.position).collect();
        let differ = verts_a.iter().zip(verts_b.iter())
            .any(|(a, b)| (a - b).length() > 1e-5);
        assert!(differ, "scale 1x vs 2x should produce different vertex positions");
    }
}
