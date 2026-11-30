//! GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry Kernel
//!
//! Provides spatial clustering, bounding spheres, normal cones, culling,
//! and hierarchical DAG multi-level-of-detail (Nanite-style) for high-density virtualized geometry.

pub mod builder;
pub mod cull;
pub mod dag_builder;
pub mod dag_cut;
pub mod dag_types;
pub mod types;

pub use builder::{MeshletBuilder, MeshletConfig};
pub use cull::{FrustumPlanes, MeshletCuller};
pub use dag_builder::{MeshletDagBuilder, MeshletDagConfig};
pub use dag_cut::{MeshletDagCutEvaluator, MeshletViewParams};
pub use dag_types::{MeshletDag, MeshletDagCut, MeshletDagLevel, MeshletDagNode};
pub use types::{Meshlet, MeshletClusterMesh, MeshletStats};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use core_math::{vec3, Mat4, Vec3};

    #[test]
    fn test_meshlet_clustering_cube() {
        let cube = Primitives::create_cube(2.0);
        let config = MeshletConfig {
            max_vertices: 64,
            max_triangles: 128,
        };
        let cluster_mesh = MeshletBuilder::build_from_mesh(&cube, config);

        assert!(!cluster_mesh.meshlets.is_empty());
        assert_eq!(cluster_mesh.total_triangles, 12);

        for m in &cluster_mesh.meshlets {
            assert!(m.vertex_count() <= 64);
            assert!(m.triangle_count() <= 128);
            assert!(m.sphere_radius() > 0.0);
            assert!(m.cone_cutoff() >= -1.0 && m.cone_cutoff() <= 1.0);

            // Verify local micro-indices reference valid vertices
            for tri in &m.triangles {
                assert!((tri[0] as usize) < m.vertex_count());
                assert!((tri[1] as usize) < m.vertex_count());
                assert!((tri[2] as usize) < m.vertex_count());
            }
        }

        let stats = cluster_mesh.compute_stats();
        assert_eq!(stats.meshlet_count, cluster_mesh.meshlets.len());
        assert!(stats.avg_triangles > 0.0);
    }

    #[test]
    fn test_meshlet_frustum_culling() {
        // Perspective camera looking down -Z
        let vp = Mat4::perspective_rh(60.0_f32.to_radians(), 1.0, 0.1, 100.0)
            * Mat4::look_at_rh(vec3(0.0, 0.0, 5.0), vec3(0.0, 0.0, 0.0), Vec3::Y);

        let frustum = FrustumPlanes::from_view_projection(vp);

        // Object directly in front of camera
        assert!(frustum.test_sphere(vec3(0.0, 0.0, 0.0), 1.0));

        // Object far behind camera
        assert!(!frustum.test_sphere(vec3(0.0, 0.0, 20.0), 1.0));

        // Object way off to the side outside FOV
        assert!(!frustum.test_sphere(vec3(100.0, 0.0, 0.0), 1.0));
    }

    #[test]
    fn test_meshlet_normal_cone_culling() {
        let mut m = Meshlet {
            vertices: vec![0, 1, 2],
            triangles: vec![[0, 1, 2]],
            bounding_sphere: ([0.0, 0.0, 0.0], 1.0),
            // Flat patch with normal pointing towards +Z
            normal_cone: ([0.0, 0.0, 1.0], 0.99),
        };

        // Camera in front (+Z): Eye at (0, 0, 5) looking at center (0, 0, 0)
        let visible = MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, 5.0));
        assert!(visible, "Patch facing camera must be visible");

        // Camera behind (-Z): Eye at (0, 0, -5) looking at center (0, 0, 0)
        let visible_behind = MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, -5.0));
        assert!(
            !visible_behind,
            "Patch facing away from camera must be culled"
        );

        // Wide cone that cannot be culled (cutoff <= 0.0)
        m.normal_cone.1 = -0.5;
        assert!(MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, -5.0)));
    }

    #[test]
    fn test_meshlet_dag_construction_sphere() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let config = MeshletDagConfig {
            meshlet_config: MeshletConfig {
                max_vertices: 32,
                max_triangles: 32,
            },
            max_levels: 4,
            group_size: 2,
        };

        let dag = MeshletDagBuilder::build_from_mesh(&sphere, config);
        assert!(!dag.nodes.is_empty(), "DAG must contain nodes");
        assert!(dag.level_count() >= 1, "DAG must have at least 1 level");
        assert!(!dag.root_nodes.is_empty(), "DAG must have root nodes");
        assert!(!dag.leaf_nodes.is_empty(), "DAG must have leaf nodes");

        // Verify root node properties
        for &rid in &dag.root_nodes {
            let root = dag.get_node(rid).unwrap();
            assert!(root.parents.is_empty());
            assert!(root.parent_error.is_infinite());
        }

        // Verify leaf node properties
        for &lid in &dag.leaf_nodes {
            let leaf = dag.get_node(lid).unwrap();
            assert_eq!(leaf.level, 0);
            assert_eq!(leaf.cluster_error, 0.0);
        }
    }

    #[test]
    fn test_meshlet_dag_cut_evaluation() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
        let config = MeshletDagConfig {
            meshlet_config: MeshletConfig {
                max_vertices: 32,
                max_triangles: 32,
            },
            max_levels: 4,
            group_size: 2,
        };

        let dag = MeshletDagBuilder::build_from_mesh(&sphere, config);

        // Very close camera with strict tolerance: should select finest LOD (leaves)
        let close_view = MeshletViewParams {
            eye_pos: vec3(0.0, 0.0, 1.2),
            fov_y_rad: 45.0f32.to_radians(),
            viewport_height_px: 1080.0,
            target_error_px: 0.1,
        };
        let fine_cut = MeshletDagCutEvaluator::evaluate_cut(&dag, &close_view);
        assert!(!fine_cut.active_clusters.is_empty());
        assert!(fine_cut.active_triangles > 0);

        // Far camera with loose tolerance: should select coarser LOD with high reduction
        let far_view = MeshletViewParams {
            eye_pos: vec3(0.0, 0.0, 50.0),
            fov_y_rad: 45.0f32.to_radians(),
            viewport_height_px: 1080.0,
            target_error_px: 5.0,
        };
        let coarse_cut = MeshletDagCutEvaluator::evaluate_cut(&dag, &far_view);
        assert!(!coarse_cut.active_clusters.is_empty());
        assert!(coarse_cut.active_triangles <= fine_cut.active_triangles);
    }
}
