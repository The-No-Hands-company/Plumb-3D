//! Kevin Weiler's Non-Manifold Radial-Edge Kernel (1986) & Baumgart's Winged-Edge Kernel (1975).
//!
//! Provides the complete non-manifold topological continuum:
//! - Arbitrary $N \ge 0$ faces incident to an edge via circular radial cycles.
//! - Wire edges (0 faces) and isolated vertices.
//! - Non-manifold junction auditing and manifold shell decomposition.
//! - Classic 1975 Winged-Edge conversion and topological traversal.

pub mod analysis;
pub mod builder;
pub mod types;
pub mod winged;

pub use analysis::RadialEdgeAudit;
pub use builder::RadialEdgeBuilder;
pub use types::{
    RadialEdge, RadialEdgeHandle, RadialEdgeMesh, RadialEdgeUse, RadialEdgeUseHandle, RadialFace,
    RadialFaceHandle, RadialLoop, RadialLoopHandle, RadialVertex, RadialVertexHandle,
};
pub use winged::{WingedEdge, WingedEdgeMesh, WingedFace, WingedVertex};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use core_math::Vec3;

    #[test]
    fn test_radial_edge_wire_edge() {
        let mut builder = RadialEdgeBuilder::new();
        let v0 = builder.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let v1 = builder.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        let e0 = builder.add_wire_edge(v0, v1);

        let mesh = builder.build();
        assert_eq!(mesh.vertex_count(), 2);
        assert_eq!(mesh.edge_count(), 1);
        assert_eq!(mesh.face_count(), 0);

        let audit = mesh.audit_topology();
        assert_eq!(audit.wire_edges, 1);
        assert_eq!(audit.manifold_edges, 0);
        assert_eq!(audit.non_manifold_edges, 0);
        assert!(!audit.is_2_manifold);
        assert!(mesh.edges[e0.0].is_wire());
    }

    #[test]
    fn test_radial_edge_t_junction_non_manifold() {
        // Create 3 faces meeting at a single shared edge (spine of a 3-page book)
        let mut builder = RadialEdgeBuilder::new();
        let spine_bottom = builder.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let spine_top = builder.add_vertex(Vec3::new(0.0, 1.0, 0.0));

        let page1 = builder.add_vertex(Vec3::new(1.0, 0.5, 0.0));
        let page2 = builder.add_vertex(Vec3::new(-1.0, 0.5, 0.0));
        let page3 = builder.add_vertex(Vec3::new(0.0, 0.5, 1.0));

        // Face 1: spine -> page1
        let _ = builder.add_face(&[spine_bottom, spine_top, page1]);
        // Face 2: spine -> page2
        let _ = builder.add_face(&[spine_bottom, spine_top, page2]);
        // Face 3: spine -> page3 (non-manifold 3rd face sharing the spine)
        let _ = builder.add_face(&[spine_bottom, spine_top, page3]);

        let mesh = builder.build();
        assert_eq!(mesh.face_count(), 3);
        assert_eq!(mesh.vertex_count(), 5);

        let audit = mesh.audit_topology();
        assert_eq!(audit.non_manifold_edges, 1);
        assert_eq!(audit.boundary_edges, 6);
        assert_eq!(audit.manifold_edges, 0);
        assert!(!audit.is_2_manifold);

        // Find the spine edge and inspect its radial cycle
        let spine_edge = mesh.edges.iter().find(|e| e.use_count == 3).unwrap();
        assert!(spine_edge.is_non_manifold());

        let spine_handle =
            RadialEdgeHandle(mesh.edges.iter().position(|e| e.use_count == 3).unwrap());
        let cycle = mesh.edge_radial_cycle(spine_handle);
        assert_eq!(cycle.len(), 3);
    }

    #[test]
    fn test_radial_edge_split_to_manifold_shells() {
        // Construct 3-page book and split it into manifold shells
        let mut builder = RadialEdgeBuilder::new();
        let s0 = builder.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let s1 = builder.add_vertex(Vec3::new(0.0, 1.0, 0.0));
        let p1 = builder.add_vertex(Vec3::new(1.0, 0.5, 0.0));
        let p2 = builder.add_vertex(Vec3::new(-1.0, 0.5, 0.0));
        let p3 = builder.add_vertex(Vec3::new(0.0, 0.5, 1.0));

        let _ = builder.add_face(&[s0, s1, p1]);
        let _ = builder.add_face(&[s0, s1, p2]);
        let _ = builder.add_face(&[s0, s1, p3]);

        let mesh = builder.build();
        let shells = mesh.split_to_manifold_shells();
        assert_eq!(shells.len(), 3);
        for shell in &shells {
            assert_eq!(shell.faces.len(), 1);
            assert_eq!(shell.vertices.len(), 3);
        }
    }

    #[test]
    fn test_radial_edge_bmesh_roundtrip() {
        // Create a 2-manifold quad in Mesh
        let mut bmesh = Mesh::new();
        let v0 = bmesh.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let v1 = bmesh.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        let v2 = bmesh.add_vertex(Vec3::new(1.0, 1.0, 0.0));
        let v3 = bmesh.add_vertex(Vec3::new(0.0, 1.0, 0.0));
        bmesh.add_face(&[v0, v1, v2, v3]).unwrap();

        // Convert to RadialEdgeMesh
        let radial = RadialEdgeMesh::from_mesh(&bmesh);
        assert_eq!(radial.vertex_count(), 4);
        assert_eq!(radial.face_count(), 1);
        assert_eq!(radial.edge_count(), 4);

        let audit = radial.audit_topology();
        assert_eq!(audit.boundary_edges, 4);
        assert_eq!(audit.non_manifold_edges, 0);
        assert_eq!(audit.wire_edges, 0);

        // Convert back to Mesh
        let roundtrip = radial.to_mesh().unwrap();
        assert_eq!(roundtrip.vertices.len(), 4);
        assert_eq!(roundtrip.faces.len(), 1);
    }

    #[test]
    fn test_winged_edge_traversal_and_roundtrip() {
        // Create a 2-manifold two-triangle quad in Mesh
        let mut bmesh = Mesh::new();
        let v0 = bmesh.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let v1 = bmesh.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        let v2 = bmesh.add_vertex(Vec3::new(1.0, 1.0, 0.0));
        let v3 = bmesh.add_vertex(Vec3::new(0.0, 1.0, 0.0));
        bmesh.add_face(&[v0, v1, v2]).unwrap();
        bmesh.add_face(&[v0, v2, v3]).unwrap();

        let winged = WingedEdgeMesh::from_mesh(&bmesh);
        assert_eq!(winged.vertices.len(), 4);
        assert_eq!(winged.faces.len(), 2);
        assert_eq!(winged.edges.len(), 5); // 4 perimeter edges + 1 shared diagonal

        // Test face edge traversal
        let f0_edges = winged.face_edges(0);
        assert_eq!(f0_edges.len(), 3);
        let f1_edges = winged.face_edges(1);
        assert_eq!(f1_edges.len(), 3);

        // Convert back to Mesh
        let bmesh2 = winged.to_mesh().unwrap();
        assert_eq!(bmesh2.faces.len(), 2);
        assert_eq!(bmesh2.vertices.len(), 4);
    }
}
