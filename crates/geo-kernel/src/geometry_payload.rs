//! Multi-Representation Copy-on-Write Geometry Payloads (Phase A — 2026/2027 Kernel).
//!
//! Separates flat GPU/SIMD-friendly Structure-of-Arrays (`SoaMesh`) from on-demand
//! topological `HalfEdge` (`Mesh`), sparse `VdbGrid`, implicit `SdfNode`, and `MeshletDag`.
//! Immutable `Arc` slices enable structural sharing across modifier stages and scene instances.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use core_math::{Vec2, Vec3};

use crate::mesh::{Mesh, MeshError, VertexKey};
use crate::meshlet::{MeshletDag, MeshletDagBuilder, MeshletDagConfig};
use crate::openvdb::VdbGrid;
use crate::sdf::SdfNode;
use crate::triangulation::{GpuVertex, RenderMesh, SubMeshRange};

/// Flat, contiguous Structure-of-Arrays triangle mesh with Copy-on-Write `Arc` buffers.
///
/// Used as the default resting geometry representation for static/dense/instanced meshes,
/// position-only deformers, and zero-copy GPU uploads.
#[derive(Debug, Clone, Default)]
pub struct SoaMesh {
    pub positions: Arc<[Vec3]>,
    pub normals: Arc<[Vec3]>,
    pub uvs: Arc<[Vec2]>,
    pub indices: Arc<[u32]>,
}

impl SoaMesh {
    /// Creates a `SoaMesh` from owned attribute vectors.
    #[must_use]
    pub fn new(
        positions: Vec<Vec3>,
        normals: Vec<Vec3>,
        uvs: Vec<Vec2>,
        indices: Vec<u32>,
    ) -> Self {
        Self {
            positions: Arc::from(positions),
            normals: Arc::from(normals),
            uvs: Arc::from(uvs),
            indices: Arc::from(indices),
        }
    }

    #[must_use]
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    #[must_use]
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty() || self.indices.is_empty()
    }

    /// Returns a new `SoaMesh` sharing `normals`, `uvs`, and `indices` with zero duplication.
    #[must_use]
    pub fn with_positions(&self, positions: Arc<[Vec3]>) -> Self {
        Self {
            positions,
            normals: Arc::clone(&self.normals),
            uvs: Arc::clone(&self.uvs),
            indices: Arc::clone(&self.indices),
        }
    }

    /// Returns a new `SoaMesh` with updated `positions` and freshly recomputed area-weighted
    /// smooth vertex normals, while sharing `uvs` and `indices` with zero duplication.
    #[must_use]
    pub fn with_deformed_positions(&self, positions: Vec<Vec3>) -> Self {
        let normals = compute_smooth_normals(&positions, &self.indices);
        Self {
            positions: Arc::from(positions),
            normals,
            uvs: Arc::clone(&self.uvs),
            indices: Arc::clone(&self.indices),
        }
    }

    /// Converts an on-demand Half-Edge `Mesh` into a flat `SoaMesh` via fan triangulation.
    #[must_use]
    pub fn from_half_edge(mesh: &Mesh) -> Self {
        let mut positions = Vec::with_capacity(mesh.vertices.len());
        let mut normals = Vec::with_capacity(mesh.vertices.len());
        let mut uvs = Vec::with_capacity(mesh.vertices.len());
        let mut indices = Vec::with_capacity(mesh.faces.len() * 3);

        let mut key_to_idx = std::collections::HashMap::with_capacity(mesh.vertices.len());
        for (vk, v) in &mesh.vertices {
            let idx = positions.len() as u32;
            key_to_idx.insert(vk, idx);
            positions.push(v.position);
            normals.push(v.normal);
            uvs.push(v.uv);
        }

        for fk in mesh.faces.keys() {
            let fverts = mesh.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let Some(&i0) = key_to_idx.get(&fverts[0]) else {
                continue;
            };
            for pair in fverts[1..].windows(2) {
                if let (Some(&i1), Some(&i2)) = (key_to_idx.get(&pair[0]), key_to_idx.get(&pair[1]))
                {
                    indices.push(i0);
                    indices.push(i1);
                    indices.push(i2);
                }
            }
        }

        Self::new(positions, normals, uvs, indices)
    }

    /// Lazily constructs an editable Half-Edge `Mesh` from flat `SoaMesh` buffers.
    pub fn to_half_edge(&self) -> Result<Mesh, MeshError> {
        let mut mesh = Mesh::new();
        let mut vkeys: Vec<VertexKey> = Vec::with_capacity(self.positions.len());
        for i in 0..self.positions.len() {
            let uv = self.uvs.get(i).copied().unwrap_or(Vec2::ZERO);
            let vk = mesh.add_vertex_with_uv(self.positions[i], uv);
            if let (Some(n), Some(v)) = (self.normals.get(i), mesh.vertices.get_mut(vk)) {
                v.normal = *n;
            }
            vkeys.push(vk);
        }

        for &[i0, i1, i2] in self.indices.as_chunks::<3>().0 {
            let (a, b, c) = (i0 as usize, i1 as usize, i2 as usize);
            if a < vkeys.len() && b < vkeys.len() && c < vkeys.len() {
                let _ = mesh.add_face(&[vkeys[a], vkeys[b], vkeys[c]]);
            }
        }
        Ok(mesh)
    }

    /// Computes a deterministic content hash for stage-cache invalidation.
    #[must_use]
    pub fn compute_content_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.positions.len().hash(&mut hasher);
        self.indices.len().hash(&mut hasher);
        for p in self.positions.iter() {
            p.x.to_bits().hash(&mut hasher);
            p.y.to_bits().hash(&mut hasher);
            p.z.to_bits().hash(&mut hasher);
        }
        for &idx in self.indices.iter() {
            idx.hash(&mut hasher);
        }
        hasher.finish()
    }

    /// Builds a hierarchical Nanite-style `MeshletDag` directly from flat `SoaMesh` buffers.
    #[must_use]
    pub fn build_meshlet_dag(&self, config: MeshletDagConfig) -> MeshletDag {
        let tris: Vec<[u32; 3]> = self.indices.as_chunks::<3>().0.to_vec();
        MeshletDagBuilder::build_from_triangles(&self.positions, &tris, config)
    }

    /// Converts flat `SoaMesh` buffers directly into a GPU-ready `RenderMesh` without Half-Edge allocation.
    #[must_use]
    pub fn to_render_mesh(&self) -> RenderMesh {
        let count = self.positions.len();
        let mut vertices = Vec::with_capacity(count);
        for i in 0..count {
            let p = self.positions[i];
            let n = self.normals.get(i).copied().unwrap_or(Vec3::Y);
            let uv = self.uvs.get(i).copied().unwrap_or(Vec2::ZERO);
            vertices.push(GpuVertex {
                position: [p.x, p.y, p.z],
                normal: [n.x, n.y, n.z],
                uv: [uv.x, uv.y],
                color: [1.0, 1.0, 1.0, 1.0],
            });
        }
        let mut wireframe_indices = Vec::with_capacity(self.indices.len() * 2);
        for &[a, b, c] in self.indices.as_chunks::<3>().0 {
            wireframe_indices.extend_from_slice(&[a, b, b, c, c, a]);
        }
        let index_count = self.indices.len() as u32;
        RenderMesh {
            vertices,
            indices: self.indices.to_vec(),
            wireframe_indices,
            submeshes: vec![SubMeshRange {
                material_id: 0,
                index_start: 0,
                index_count,
            }],
        }
    }
}

/// Computes area-weighted smooth vertex normals from flat `positions` and triangle `indices`.
#[must_use]
pub fn compute_smooth_normals(positions: &[Vec3], indices: &[u32]) -> Arc<[Vec3]> {
    use rayon::prelude::*;

    let mut accum = vec![Vec3::ZERO; positions.len()];
    for &[i0_u, i1_u, i2_u] in indices.as_chunks::<3>().0 {
        let (i0, i1, i2) = (i0_u as usize, i1_u as usize, i2_u as usize);
        let (Some(&p0), Some(&p1), Some(&p2)) =
            (positions.get(i0), positions.get(i1), positions.get(i2))
        else {
            continue;
        };
        let face_n = (p1 - p0).cross(p2 - p0);
        accum[i0] += face_n;
        accum[i1] += face_n;
        accum[i2] += face_n;
    }

    if accum.len() >= 2048 {
        accum.par_iter_mut().for_each(|n| {
            *n = n.normalize_or(Vec3::Y);
        });
    } else {
        for n in &mut accum {
            *n = n.normalize_or(Vec3::Y);
        }
    }
    Arc::from(accum)
}

/// Typed, Copy-on-Write geometry payload supporting multiple domain representations.
#[derive(Debug, Clone)]
pub enum GeometryPayload {
    Soa(Arc<SoaMesh>),
    HalfEdge(Arc<Mesh>),
    Vdb(Arc<VdbGrid>),
    Sdf(Arc<SdfNode>),
    Meshlet(Arc<MeshletDag>),
}

impl GeometryPayload {
    /// Wraps a `SoaMesh` in an `Arc`-shared `GeometryPayload`.
    #[must_use]
    pub fn from_soa(mesh: SoaMesh) -> Self {
        Self::Soa(Arc::new(mesh))
    }

    /// Wraps a Half-Edge `Mesh` in an `Arc`-shared `GeometryPayload`.
    #[must_use]
    pub fn from_half_edge(mesh: Mesh) -> Self {
        Self::HalfEdge(Arc::new(mesh))
    }

    #[must_use]
    pub fn as_soa(&self) -> Option<&Arc<SoaMesh>> {
        match self {
            Self::Soa(m) => Some(m),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_half_edge(&self) -> Option<&Arc<Mesh>> {
        match self {
            Self::HalfEdge(m) => Some(m),
            _ => None,
        }
    }

    /// Returns an `Arc<Mesh>`, converting `SoaMesh` lazily on-demand if needed.
    pub fn to_half_edge_cow(&self) -> Result<Arc<Mesh>, MeshError> {
        match self {
            Self::HalfEdge(m) => Ok(Arc::clone(m)),
            Self::Soa(soa) => Ok(Arc::new(soa.to_half_edge()?)),
            Self::Vdb(_) | Self::Sdf(_) | Self::Meshlet(_) => Err(MeshError::InvariantFailed(
                "Payload is not directly convertible to HalfEdge without extraction".to_string(),
            )),
        }
    }

    /// Returns an `Arc<SoaMesh>`, converting `HalfEdge` on-demand if needed.
    #[must_use]
    pub fn to_soa_cow(&self) -> Option<Arc<SoaMesh>> {
        match self {
            Self::Soa(soa) => Some(Arc::clone(soa)),
            Self::HalfEdge(he) => Some(Arc::new(SoaMesh::from_half_edge(he))),
            _ => None,
        }
    }

    /// Computes a deterministic hash of the payload's identity/contents for stage caching.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        std::mem::discriminant(self).hash(&mut hasher);
        match self {
            Self::Soa(soa) => soa.compute_content_hash().hash(&mut hasher),
            Self::HalfEdge(he) => {
                he.vertices.len().hash(&mut hasher);
                he.edges.len().hash(&mut hasher);
                he.faces.len().hash(&mut hasher);
                for v in he.vertices.values() {
                    v.position.x.to_bits().hash(&mut hasher);
                    v.position.y.to_bits().hash(&mut hasher);
                    v.position.z.to_bits().hash(&mut hasher);
                }
            }
            Self::Vdb(vdb) => (Arc::as_ptr(vdb) as usize).hash(&mut hasher),
            Self::Sdf(sdf) => (Arc::as_ptr(sdf) as usize).hash(&mut hasher),
            Self::Meshlet(dag) => (Arc::as_ptr(dag) as usize).hash(&mut hasher),
        }
        hasher.finish()
    }

    /// Computes an approximate local-space `(center, radius)` bounding sphere for picking & camera focus.
    #[must_use]
    pub fn bounding_sphere(&self) -> (Vec3, f32) {
        match self {
            Self::Soa(soa) => {
                if soa.positions.is_empty() {
                    return (Vec3::ZERO, 1.0);
                }
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for &p in soa.positions.iter() {
                    min = min.min(p);
                    max = max.max(p);
                }
                let center = (min + max) * 0.5;
                let radius = ((max - min) * 0.5).length().max(0.25);
                (center, radius)
            }
            Self::HalfEdge(he) => {
                let aabb = he.compute_aabb();
                (aabb.center(), (aabb.extents().length() * 0.5).max(0.25))
            }
            Self::Sdf(sdf) => match sdf.as_ref() {
                SdfNode::Primitive(crate::sdf::SdfPrimitive::Mandelbulb { radius, .. }) => {
                    (Vec3::ZERO, radius.max(0.25))
                }
                SdfNode::Primitive(crate::sdf::SdfPrimitive::Sphere { radius }) => {
                    (Vec3::ZERO, radius.max(0.25))
                }
                SdfNode::Primitive(crate::sdf::SdfPrimitive::BoxExact { half_extents }) => {
                    (Vec3::ZERO, half_extents.length().max(0.25))
                }
                SdfNode::Primitive(crate::sdf::SdfPrimitive::Torus {
                    major_radius,
                    minor_radius,
                }) => (Vec3::ZERO, (major_radius + minor_radius).max(0.25)),
                _ => (Vec3::ZERO, 1.5),
            },
            Self::Meshlet(dag) => {
                if dag.nodes.is_empty() {
                    return (Vec3::ZERO, 1.5);
                }
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for node in &dag.nodes {
                    let c = node.meshlet.sphere_center();
                    let r = Vec3::splat(node.meshlet.bounding_sphere.1.max(0.0));
                    min = min.min(c - r);
                    max = max.max(c + r);
                }
                let center = (min + max) * 0.5;
                let radius = ((max - min) * 0.5).length().max(0.25);
                (center, radius)
            }
            Self::Vdb(_) => (Vec3::ZERO, 1.5),
        }
    }
}

/// Lightweight, copyable handle to an immutable `GeometryPayload` for zero-copy instancing.
#[derive(Debug, Clone)]
pub struct GeometryHandle(pub Arc<GeometryPayload>);

impl GeometryHandle {
    #[must_use]
    pub fn new(payload: GeometryPayload) -> Self {
        Self(Arc::new(payload))
    }

    #[must_use]
    pub fn payload(&self) -> &GeometryPayload {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_soa_roundtrip_preserves_cube_geometry() {
        let cube = Primitives::create_cube(2.0);
        let soa = SoaMesh::from_half_edge(&cube);
        assert_eq!(soa.vertex_count(), 8);
        assert_eq!(soa.triangle_count(), 12);

        let rebuilt = soa.to_half_edge().expect("rebuild half-edge");
        assert_eq!(rebuilt.vertices.len(), 8);
        assert_eq!(rebuilt.faces.len(), 12);
    }

    #[test]
    fn test_soa_cow_with_positions_shares_indices_and_uvs() {
        let cube = Primitives::create_cube(2.0);
        let soa = SoaMesh::from_half_edge(&cube);
        let new_pos: Vec<Vec3> = soa.positions.iter().map(|&p| p + Vec3::Y).collect();
        let moved = soa.with_positions(Arc::from(new_pos));

        assert!(Arc::ptr_eq(&soa.indices, &moved.indices));
        assert!(Arc::ptr_eq(&soa.normals, &moved.normals));
        assert!(Arc::ptr_eq(&soa.uvs, &moved.uvs));
        assert!(!Arc::ptr_eq(&soa.positions, &moved.positions));
    }

    #[test]
    fn test_bounding_sphere_when_mandelbulb_sdf_should_return_configured_radius() {
        let sdf = SdfNode::Primitive(crate::sdf::SdfPrimitive::Mandelbulb {
            power: 8.0,
            iterations: 8,
            bailout: 2.0,
            radius: 2.5,
            color: [0.45, 0.72, 0.92],
        });
        let payload = GeometryPayload::Sdf(Arc::new(sdf));
        let (center, radius) = payload.bounding_sphere();
        assert_eq!(center, Vec3::ZERO);
        assert!((radius - 2.5).abs() < 1e-5);
    }

    #[test]
    fn test_with_deformed_positions_when_skewed_should_recompute_normals() {
        let cube = Primitives::create_cube(2.0);
        let soa = SoaMesh::from_half_edge(&cube);
        let mut deformed_pos = soa.positions.to_vec();
        for p in &mut deformed_pos {
            p.y += p.x * 0.5;
        }
        let updated = soa.with_deformed_positions(deformed_pos);
        assert!(Arc::ptr_eq(&soa.indices, &updated.indices));
        assert!(!Arc::ptr_eq(&soa.normals, &updated.normals));
        assert!(updated.normals.iter().all(|n| n.is_finite() && n.length() > 0.9));
    }
}
