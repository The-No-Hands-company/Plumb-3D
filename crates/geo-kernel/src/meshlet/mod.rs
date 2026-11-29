//! GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry Kernel
//!
//! Provides spatial clustering, bounding spheres, normal cones, and culling
//! for high-density virtualized geometry.

pub mod builder;
pub mod cull;
pub mod types;

pub use builder::{MeshletBuilder, MeshletConfig};
pub use cull::{FrustumPlanes, MeshletCuller};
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
        // Center - Eye = (0, 0, -5), view_dir = (0, 0, -1)
        // dot(view_dir, cone_axis) = -1.0 < sin(theta) => Visible!
        let visible = MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, 5.0));
        assert!(visible, "Patch facing camera must be visible");

        // Camera behind (-Z): Eye at (0, 0, -5) looking at center (0, 0, 0)
        // Center - Eye = (0, 0, +5), view_dir = (0, 0, +1)
        // dot(view_dir, cone_axis) = +1.0 >= sin(theta) => Culled!
        let visible_behind = MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, -5.0));
        assert!(!visible_behind, "Patch facing away from camera must be culled");

        // Wide cone that cannot be culled (cutoff <= 0.0)
        m.normal_cone.1 = -0.5;
        assert!(MeshletCuller::test_normal_cone(&m, vec3(0.0, 0.0, -5.0)));
    }
}
