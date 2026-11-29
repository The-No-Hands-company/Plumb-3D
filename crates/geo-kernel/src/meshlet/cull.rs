use super::types::Meshlet;
use core_math::{Mat4, Vec3, Vec4};

/// Camera Frustum representing the 6 clipping planes
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrustumPlanes {
    /// Planes in format [a, b, c, d] where ax + by + cz + d = 0, with [a, b, c] normalized
    pub planes: [Vec4; 6],
}

impl FrustumPlanes {
    /// Extracts the 6 normalized frustum planes from a view-projection matrix (Gribb & Hartmann algorithm)
    pub fn from_view_projection(vp: Mat4) -> Self {
        let cols = vp.to_cols_array_2d();

        // Row vectors extracted from column-major matrix
        let row0 = Vec4::new(cols[0][0], cols[1][0], cols[2][0], cols[3][0]);
        let row1 = Vec4::new(cols[0][1], cols[1][1], cols[2][1], cols[3][1]);
        let row2 = Vec4::new(cols[0][2], cols[1][2], cols[2][2], cols[3][2]);
        let row3 = Vec4::new(cols[0][3], cols[1][3], cols[2][3], cols[3][3]);

        // Left, Right, Bottom, Top, Near, Far planes
        let mut planes = [
            row3 + row0, // Left:   w + x >= 0
            row3 - row0, // Right:  w - x >= 0
            row3 + row1, // Bottom: w + y >= 0
            row3 - row1, // Top:    w - y >= 0
            row2,        // Near:   z >= 0 (WGPU 0 to 1 depth)
            row3 - row2, // Far:    w - z >= 0
        ];

        // Normalize plane equations so distance calculation is exact Euclidean distance
        for p in &mut planes {
            let normal_len = Vec3::new(p.x, p.y, p.z).length();
            if normal_len > 1e-6 {
                *p *= 1.0 / normal_len;
            }
        }

        Self { planes }
    }

    /// Tests if a bounding sphere is inside or intersecting the frustum
    /// Returns `true` if visible, `false` if completely outside
    pub fn test_sphere(&self, center: Vec3, radius: f32) -> bool {
        for p in &self.planes {
            let dist = p.x * center.x + p.y * center.y + p.z * center.z + p.w;
            if dist < -radius {
                return false; // Outside this clipping plane
            }
        }
        true
    }
}

/// Meshlet culling test evaluator
pub struct MeshletCuller;

impl MeshletCuller {
    /// Tests if a meshlet is visible against the camera frustum planes
    pub fn test_frustum(meshlet: &Meshlet, frustum: &FrustumPlanes) -> bool {
        frustum.test_sphere(meshlet.sphere_center(), meshlet.sphere_radius())
    }

    /// Tests if a meshlet is front-facing or should be culled via cluster normal cone culling
    /// Returns `true` if potentially visible, `false` if definitely back-facing
    pub fn test_normal_cone(meshlet: &Meshlet, camera_eye: Vec3) -> bool {
        let cutoff = meshlet.cone_cutoff();
        // If cone cutoff is negative, cluster is wider than a hemisphere and cannot be backface culled
        if cutoff <= 0.0 {
            return true;
        }

        let center = meshlet.sphere_center();
        let to_cluster = center - camera_eye;
        let dist_sq = to_cluster.length_squared();
        if dist_sq <= 1e-6 {
            return true;
        }

        let view_dir = to_cluster * (1.0 / dist_sq.sqrt());
        let axis = meshlet.cone_axis();

        // Sin(theta) cutoff threshold
        let sin_cutoff = (1.0 - cutoff * cutoff).max(0.0).sqrt();

        // If view_dir . axis >= sin_cutoff, all faces in the cone point away from the eye
        let dot = view_dir.dot(axis);
        dot < sin_cutoff
    }

    /// Combined visibility test: frustum culling AND normal cone backface culling
    pub fn test_visibility(
        meshlet: &Meshlet,
        frustum: &FrustumPlanes,
        camera_eye: Vec3,
        enable_frustum: bool,
        enable_cone: bool,
    ) -> bool {
        if enable_frustum && !Self::test_frustum(meshlet, frustum) {
            return false;
        }

        if enable_cone && !Self::test_normal_cone(meshlet, camera_eye) {
            return false;
        }

        true
    }
}
