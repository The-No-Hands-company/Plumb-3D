use crate::corner_table::table::CornerTable;
use crate::mesh::{Mesh, VertexKey};
use std::collections::HashMap;

impl CornerTable {
    /// Constructs a CornerTable from an existing triangle Mesh
    pub fn from_mesh(mesh: &Mesh) -> Self {
        let mut ct = CornerTable::new();

        // 1. Map VertexKey -> dense u32 index
        let mut vk_to_idx: HashMap<VertexKey, u32> = HashMap::with_capacity(mesh.vertices.len());
        for (vk, v) in &mesh.vertices {
            let idx = ct.positions.len() as u32;
            ct.positions.push(v.position);
            ct.normals.push(v.normal);
            ct.masks.push(v.sculpt_mask);
            ct.colors.push(v.color);
            vk_to_idx.insert(vk, idx);
        }

        // 2. Collect triangle faces
        for fk in mesh.faces.keys() {
            let v_keys = mesh.face_vertices(fk);
            if v_keys.len() < 3 {
                continue;
            }

            // Fan triangulation for arbitrary convex polygons
            let v0 = vk_to_idx[&v_keys[0]];
            for i in 1..v_keys.len() - 1 {
                let v1 = vk_to_idx[&v_keys[i]];
                let v2 = vk_to_idx[&v_keys[i + 1]];

                ct.v.push(v0);
                ct.v.push(v1);
                ct.v.push(v2);
                ct.active_triangles.push(true);
            }
        }

        // 3. Build opposite table O
        ct.rebuild_opposites();
        ct.recalculate_normals();
        ct
    }

    /// Converts CornerTable back into a clean 2-manifold Mesh
    pub fn to_mesh(&self) -> Mesh {
        let mut mesh = Mesh::new();

        // 1. Add all active vertices
        let mut idx_to_vk: Vec<Option<VertexKey>> = vec![None; self.positions.len()];
        let mut referenced_vertices = vec![false; self.positions.len()];

        for t in 0..self.triangle_count() {
            if self.active_triangles[t] {
                referenced_vertices[self.v[t * 3] as usize] = true;
                referenced_vertices[self.v[t * 3 + 1] as usize] = true;
                referenced_vertices[self.v[t * 3 + 2] as usize] = true;
            }
        }

        for (idx, &is_ref) in referenced_vertices.iter().enumerate() {
            if is_ref {
                let vk = mesh.add_vertex(self.positions[idx]);
                idx_to_vk[idx] = Some(vk);
            }
        }

        // 2. Add faces
        for t in 0..self.triangle_count() {
            if !self.active_triangles[t] {
                continue;
            }
            let i0 = self.v[t * 3] as usize;
            let i1 = self.v[t * 3 + 1] as usize;
            let i2 = self.v[t * 3 + 2] as usize;

            if let (Some(v0), Some(v1), Some(v2)) = (idx_to_vk[i0], idx_to_vk[i1], idx_to_vk[i2]) {
                if v0 != v1 && v1 != v2 && v2 != v0 {
                    let _ = mesh.add_face(&[v0, v1, v2]);
                }
            }
        }

        mesh
    }

    /// Copies deformed positions and normals from a topology-preserving `CornerTable`
    /// back onto `mesh` in O(V) without rebuilding half-edges.
    pub fn sync_positions_and_normals_to_mesh(&self, mesh: &mut Mesh) -> bool {
        if self.positions.len() != mesh.vertices.len() {
            return false;
        }
        for (i, ((_, v), (&pos, &norm))) in mesh
            .vertices
            .iter_mut()
            .zip(self.positions.iter().zip(self.normals.iter()))
            .enumerate()
        {
            v.position = pos;
            v.normal = norm;
            if let Some(&m) = self.masks.get(i) {
                v.sculpt_mask = m;
            }
            if let Some(&c) = self.colors.get(i) {
                v.color = c;
            }
        }
        true
    }
}
