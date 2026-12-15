//! Compact Tangent-Space Multiresolution Storage (`v1.191.0`).
//!
//! Stores per-level vertex positions, normals, and tangent-space displacement
//! deltas in flat contiguous `Vec<Vec3>` buffers (~36 bytes/vertex instead of
//! full `HalfEdge Mesh` connectivity), enabling multi-million-poly level
//! propagation with minimal RAM overhead.

use crate::corner_table::table::CornerTable;
use crate::mesh::Mesh;
use core_math::Vec3;

/// Compact flat-array representation of one multiresolution subdivision level.
#[derive(Debug, Clone, Default)]
pub struct CompactMultiresLevel {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub tangent_deltas: Vec<Vec3>,
}

impl CompactMultiresLevel {
    /// Captures a compact level from a `Mesh` and optional base `Mesh`.
    #[must_use]
    pub fn from_mesh_pair(fine: &Mesh, base: Option<&Mesh>) -> Self {
        let mut positions = Vec::with_capacity(fine.vertices.len());
        let mut normals = Vec::with_capacity(fine.vertices.len());
        let mut tangent_deltas = Vec::with_capacity(fine.vertices.len());

        if let Some(b) = base.filter(|b| b.vertices.len() == fine.vertices.len()) {
            for (fv, bv) in fine.vertices.values().zip(b.vertices.values()) {
                positions.push(fv.position);
                normals.push(fv.normal);
                let delta = fv.position - bv.position;
                let (t, bit, n) = ortho_tangent_frame(bv.normal);
                tangent_deltas.push(Vec3::new(delta.dot(t), delta.dot(bit), delta.dot(n)));
            }
        } else {
            for fv in fine.vertices.values() {
                positions.push(fv.position);
                normals.push(fv.normal);
                tangent_deltas.push(Vec3::ZERO);
            }
        }

        Self {
            positions,
            normals,
            tangent_deltas,
        }
    }

    /// Updates positions and normals directly from a sculpted `CornerTable`.
    pub fn update_from_corner_table(&mut self, ct: &CornerTable, base_positions: &[Vec3], base_normals: &[Vec3]) {
        if self.positions.len() != ct.positions.len() {
            self.positions = ct.positions.clone();
            self.normals = ct.normals.clone();
            self.tangent_deltas.resize(ct.positions.len(), Vec3::ZERO);
        } else {
            self.positions.copy_from_slice(&ct.positions);
            self.normals.copy_from_slice(&ct.normals);
        }

        if base_positions.len() == ct.positions.len() && base_normals.len() == ct.positions.len() {
            for i in 0..ct.positions.len() {
                let delta = ct.positions[i] - base_positions[i];
                let (t, bit, n) = ortho_tangent_frame(base_normals[i]);
                self.tangent_deltas[i] = Vec3::new(delta.dot(t), delta.dot(bit), delta.dot(n));
            }
        }
    }

    /// Reconstructs world-space positions onto a deformed base level using stored tangent-space deltas.
    pub fn reconstruct_over_base(&mut self, base_positions: &[Vec3], base_normals: &[Vec3]) {
        let count = self
            .tangent_deltas
            .len()
            .min(base_positions.len())
            .min(base_normals.len());
        self.positions.resize(count, Vec3::ZERO);
        self.normals.resize(count, Vec3::Y);
        for i in 0..count {
            let (t, bit, n) = ortho_tangent_frame(base_normals[i]);
            let d = self.tangent_deltas[i];
            self.positions[i] = base_positions[i] + t * d.x + bit * d.y + n * d.z;
            self.normals[i] = n;
        }
    }

    /// Approximate RAM footprint of this compact level in bytes.
    #[must_use]
    pub fn ram_bytes(&self) -> usize {
        (self.positions.capacity() + self.normals.capacity() + self.tangent_deltas.capacity())
            * std::mem::size_of::<Vec3>()
    }
}

/// Multi-level compact tangent-space multiresolution stack.
#[derive(Debug, Clone, Default)]
pub struct CompactMultiresStack {
    pub levels: Vec<CompactMultiresLevel>,
}

impl CompactMultiresStack {
    /// Rebuilds the compact stack from existing `Mesh` level/base pairs.
    pub fn sync_from_meshes(&mut self, levels: &[Mesh], base_levels: &[Mesh]) {
        self.levels.clear();
        self.levels.reserve(levels.len());
        for (i, lvl) in levels.iter().enumerate() {
            self.levels
                .push(CompactMultiresLevel::from_mesh_pair(lvl, base_levels.get(i)));
        }
    }

    /// Total compact RAM usage across all levels in megabytes.
    #[must_use]
    pub fn total_ram_mb(&self) -> f32 {
        let bytes: usize = self.levels.iter().map(CompactMultiresLevel::ram_bytes).sum();
        bytes as f32 / (1024.0 * 1024.0)
    }

    /// Estimated RAM in megabytes if the same vertex counts were stored as full Half-Edge meshes.
    #[must_use]
    pub fn estimated_halfedge_ram_mb(&self) -> f32 {
        let verts: usize = self.levels.iter().map(|l| l.positions.len()).sum();
        // ~280 bytes/vertex for SlotMap vertex + 4 half-edges + 1 face
        (verts * 280) as f32 / (1024.0 * 1024.0)
    }

    /// Copies compact positions and normals for `level_idx` onto `mesh` in O(V) without cloning topology.
    pub fn apply_to_mesh_positions(&self, level_idx: usize, mesh: &mut Mesh) -> bool {
        let Some(lvl) = self.levels.get(level_idx) else {
            return false;
        };
        if lvl.positions.len() != mesh.vertices.len() {
            return false;
        }
        for ((_, v), (&p, &n)) in mesh
            .vertices
            .iter_mut()
            .zip(lvl.positions.iter().zip(lvl.normals.iter()))
        {
            v.position = p;
            v.normal = n;
        }
        true
    }
}

#[inline]
fn ortho_tangent_frame(normal: Vec3) -> (Vec3, Vec3, Vec3) {
    let n = normal.normalize_or_zero();
    if n.length_squared() < 1e-6 {
        return (Vec3::X, Vec3::Z, Vec3::Y);
    }
    let up = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let t = up.cross(n).normalize_or_zero();
    let b = n.cross(t).normalize_or_zero();
    (t, b, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_compact_multires_reconstruct_preserves_tangent_detail() {
        let base = Primitives::create_cube(1.0);
        let mut fine = base.clone();
        for v in fine.vertices.values_mut() {
            v.position += v.normal * 0.2;
        }
        let mut lvl = CompactMultiresLevel::from_mesh_pair(&fine, Some(&base));
        let shifted_pos: Vec<Vec3> = base
            .vertices
            .values()
            .map(|v| v.position + Vec3::new(2.0, 0.0, 0.0))
            .collect();
        let shifted_norm: Vec<Vec3> = base.vertices.values().map(|v| v.normal).collect();
        lvl.reconstruct_over_base(&shifted_pos, &shifted_norm);
        assert!(lvl.positions[0].distance(shifted_pos[0]) > 0.15);
    }
}
