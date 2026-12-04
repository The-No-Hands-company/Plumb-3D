use super::types::{CellHandle, HalfFaceMesh};
use crate::mesh::Mesh;
use core_math::Vec3;
use std::collections::HashMap;

/// Utility for extracting 2-manifold BMesh boundary surfaces from volumetric polyhedral meshes
pub struct VolumetricBoundaryExtractor;

impl VolumetricBoundaryExtractor {
    /// Extracts the outer boundary surface of a volumetric mesh into a 2-manifold BMesh
    pub fn extract_boundary_bmesh(vol_mesh: &HalfFaceMesh) -> Mesh {
        let mut bmesh = Mesh::new();
        let mut v_map: HashMap<u32, crate::mesh::VertexKey> = HashMap::new();

        for hf_idx in 0..vol_mesh.half_faces.len() {
            let hf_handle = super::types::HalfFaceHandle(hf_idx as u32);
            if vol_mesh.is_boundary_half_face(hf_handle) {
                let hf = &vol_mesh.half_faces[hf_idx];
                let mut polygon_vertices = Vec::new();

                for &he_handle in &hf.half_edges {
                    let he = &vol_mesh.half_edges[he_handle.0 as usize];
                    let v_idx = he.from.0;

                    let vk = *v_map.entry(v_idx).or_insert_with(|| {
                        let pos = vol_mesh.vertices[v_idx as usize].position;
                        bmesh.add_vertex(pos)
                    });
                    polygon_vertices.push(vk);
                }

                if polygon_vertices.len() >= 3 {
                    let _ = bmesh.add_face(&polygon_vertices);
                }
            }
        }

        bmesh
    }

    /// Extracts an individual polyhedral cell into an isolated 2-manifold BMesh
    #[must_use]
    pub fn extract_cell_bmesh(vol_mesh: &HalfFaceMesh, cell: CellHandle) -> Option<Mesh> {
        let c = vol_mesh.cells.get(cell.0 as usize)?;
        let mut bmesh = Mesh::new();
        let mut v_map: HashMap<u32, crate::mesh::VertexKey> = HashMap::new();

        for &hf_handle in &c.half_faces {
            let hf = &vol_mesh.half_faces[hf_handle.0 as usize];
            let mut polygon_vertices = Vec::new();

            for &he_handle in &hf.half_edges {
                let he = &vol_mesh.half_edges[he_handle.0 as usize];
                let v_idx = he.from.0;

                let vk = *v_map.entry(v_idx).or_insert_with(|| {
                    let pos = vol_mesh.vertices[v_idx as usize].position;
                    bmesh.add_vertex(pos)
                });
                polygon_vertices.push(vk);
            }

            if polygon_vertices.len() >= 3 {
                let _ = bmesh.add_face(&polygon_vertices);
            }
        }

        Some(bmesh)
    }

    /// Extracts all polyhedral cells as separate BMesh objects with radial explosion displacement
    pub fn extract_exploded_cells(
        vol_mesh: &HalfFaceMesh,
        explosion_distance: f32,
    ) -> Vec<(Mesh, Vec3)> {
        let mut exploded = Vec::with_capacity(vol_mesh.cells.len());
        if vol_mesh.cells.is_empty() {
            return exploded;
        }

        // Global centroid of all cells
        let mut global_center = Vec3::ZERO;
        for c in &vol_mesh.cells {
            global_center += c.centroid;
        }
        global_center /= vol_mesh.cells.len() as f32;

        for (cid, _) in vol_mesh.cells.iter().enumerate() {
            let ch = CellHandle(cid as u32);
            if let Some(mut cell_bmesh) = Self::extract_cell_bmesh(vol_mesh, ch) {
                let c = &vol_mesh.cells[cid];
                let dir = (c.centroid - global_center).normalize_or_zero();
                let offset = dir * explosion_distance;

                // Displace vertices
                for (_, v) in &mut cell_bmesh.vertices {
                    v.position += offset;
                }

                exploded.push((cell_bmesh, offset));
            }
        }

        exploded
    }
}
