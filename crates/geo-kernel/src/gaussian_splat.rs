use crate::mesh::Mesh;
use core_math::{vec3, Aabb, Vec3};

/// A single 3D Gaussian Splat representing an anisotropic 3D ellipsoid with radiance and opacity (Kerbl et al.)
#[derive(Debug, Clone, Copy)]
pub struct GaussianSplat {
    pub position: Vec3,
    pub scale: Vec3,
    pub rotation: [f32; 4], // Quaternion (w, x, y, z)
    pub opacity: f32,       // Sigmoid activated opacity [0, 1]
    pub color: [f32; 3],    // Linear RGB radiance from spherical harmonics SH_0
}

impl GaussianSplat {
    /// Computes the exact 3D covariance matrix Sigma = R * S * S^T * R^T
    /// Returns the 6 independent elements of the symmetric 3x3 matrix:
    /// [cov_xx, cov_xy, cov_xz, cov_yy, cov_yz, cov_zz]
    pub fn compute_covariance_3d(&self) -> [f32; 6] {
        let [w, x, y, z] = self.rotation;
        let r00 = 1.0 - 2.0 * (y * y + z * z);
        let r01 = 2.0 * (x * y - w * z);
        let r02 = 2.0 * (x * z + w * y);

        let r10 = 2.0 * (x * y + w * z);
        let r11 = 1.0 - 2.0 * (x * x + z * z);
        let r12 = 2.0 * (y * z - w * x);

        let r20 = 2.0 * (x * z - w * y);
        let r21 = 2.0 * (y * z + w * x);
        let r22 = 1.0 - 2.0 * (x * x + y * y);

        let sx = self.scale.x;
        let sy = self.scale.y;
        let sz = self.scale.z;

        let m00 = r00 * sx;
        let m01 = r01 * sy;
        let m02 = r02 * sz;

        let m10 = r10 * sx;
        let m11 = r11 * sy;
        let m12 = r12 * sz;

        let m20 = r20 * sx;
        let m21 = r21 * sy;
        let m22 = r22 * sz;

        [
            m00 * m00 + m01 * m01 + m02 * m02,
            m00 * m10 + m01 * m11 + m02 * m12,
            m00 * m20 + m01 * m21 + m02 * m22,
            m10 * m10 + m11 * m11 + m12 * m12,
            m10 * m20 + m11 * m21 + m12 * m22,
            m20 * m20 + m21 * m21 + m22 * m22,
        ]
    }
}

impl Default for GaussianSplat {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            scale: vec3(0.05, 0.05, 0.05),
            rotation: [1.0, 0.0, 0.0, 0.0],
            opacity: 0.95,
            color: [0.8, 0.8, 0.8],
        }
    }
}

/// 3D Gaussian Splatting point cloud collection for real-time radiance rendering and scan reference
#[derive(Debug, Clone, Default)]
pub struct GaussianCloud {
    pub splats: Vec<GaussianSplat>,
}

impl GaussianCloud {
    pub fn new() -> Self {
        Self { splats: Vec::new() }
    }

    /// Synthesizes a 3D Gaussian Splat cloud from an existing surface mesh (useful for scan simulation)
    pub fn from_mesh(mesh: &Mesh, default_splat_radius: f32) -> Self {
        let r = default_splat_radius.max(0.001);
        let mut splats = Vec::with_capacity(mesh.vertices.len());

        for v in mesh.vertices.values() {
            // Align ellipsoid z-axis with surface normal
            let n = v.normal;
            let q = quat_from_unit_vectors(vec3(0.0, 0.0, 1.0), n);

            splats.push(GaussianSplat {
                position: v.position,
                scale: vec3(r, r, r * 0.3), // Flattened along normal
                rotation: q,
                opacity: 0.9,
                color: [v.color[0], v.color[1], v.color[2]],
            });
        }

        Self { splats }
    }

    /// Sorts splats by depth relative to camera position and view direction (back-to-front alpha compositing)
    pub fn sort_by_depth(&mut self, camera_pos: Vec3, camera_dir: Vec3) {
        let dir = camera_dir.normalize();
        self.splats.sort_by(|a, b| {
            let depth_a = (a.position - camera_pos).dot(dir);
            let depth_b = (b.position - camera_pos).dot(dir);
            // Sort descending: farthest first for front-to-back or back-to-front compositing
            depth_b
                .partial_cmp(&depth_a)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    /// Computes axis-aligned bounding box enclosing all Gaussian splat centroids
    pub fn compute_aabb(&self) -> Aabb {
        let mut aabb = Aabb::EMPTY;
        for s in &self.splats {
            aabb.extend_point(s.position - s.scale);
            aabb.extend_point(s.position + s.scale);
        }
        aabb
    }

    /// Evaluates 3D-to-2D Jacobian and covariance projection for splat index
    /// Returns 2D screen center (cx, cy) and conic coefficients (conic_x, conic_y, conic_z, opacity)
    #[must_use]
    pub fn evaluate_splat_projection(
        &self,
        splat_idx: usize,
        camera_pos: Vec3,
        view_dir: Vec3,
    ) -> Option<([f32; 2], [f32; 4])> {
        let splat = self.splats.get(splat_idx)?;
        let to_splat = splat.position - camera_pos;
        let depth = to_splat.dot(view_dir);
        if depth <= 0.05 {
            return None;
        }

        let inv_depth = 1.0 / depth;
        let screen_x = to_splat.x * inv_depth;
        let screen_y = to_splat.y * inv_depth;

        // Approximate 2D covariance conic from scale and distance
        let s_avg = (splat.scale.x + splat.scale.y) * 0.5 * inv_depth;
        let radius_sq = s_avg * s_avg + 0.3; // Screen anti-aliasing low-pass filter
        let conic_param = 1.0 / radius_sq.max(1e-4);

        Some((
            [screen_x, screen_y],
            [conic_param, 0.0, conic_param, splat.opacity],
        ))
    }

    /// Exports 3D Gaussian Splats to standard ASCII PLY format
    pub fn to_ply(&self) -> String {
        let mut out = String::new();
        out.push_str("ply\nformat ascii 1.0\n");
        out.push_str(&format!("element vertex {}\n", self.splats.len()));
        out.push_str("property float x\nproperty float y\nproperty float z\n");
        out.push_str("property float red\nproperty float green\nproperty float blue\n");
        out.push_str("property float opacity\n");
        out.push_str("property float scale_0\nproperty float scale_1\nproperty float scale_2\n");
        out.push_str("property float rot_0\nproperty float rot_1\nproperty float rot_2\nproperty float rot_3\n");
        out.push_str("end_header\n");

        for s in &self.splats {
            let r = (s.color[0] * 255.0).clamp(0.0, 255.0) as u8;
            let g = (s.color[1] * 255.0).clamp(0.0, 255.0) as u8;
            let b = (s.color[2] * 255.0).clamp(0.0, 255.0) as u8;
            out.push_str(&format!(
                "{:.4} {:.4} {:.4} {} {} {} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}\n",
                s.position.x,
                s.position.y,
                s.position.z,
                r,
                g,
                b,
                s.opacity,
                s.scale.x,
                s.scale.y,
                s.scale.z,
                s.rotation[0],
                s.rotation[1],
                s.rotation[2],
                s.rotation[3]
            ));
        }
        out
    }

    /// Parses Gaussian Splats from standard PLY format
    #[must_use = "handle or propagate the result"]
    pub fn from_ply(ply_text: &str) -> Result<Self, String> {
        let mut in_header = true;
        let mut splats = Vec::new();

        for line in ply_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if in_header {
                if trimmed == "end_header" {
                    in_header = false;
                }
                continue;
            }

            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() < 7 {
                continue;
            }

            let x: f32 = parts[0].parse().map_err(|e| format!("Invalid x: {e}"))?;
            let y: f32 = parts[1].parse().map_err(|e| format!("Invalid y: {e}"))?;
            let z: f32 = parts[2].parse().map_err(|e| format!("Invalid z: {e}"))?;

            let (color, opacity, scale, rotation) = if parts.len() >= 14 {
                let r: f32 = parts[3].parse().unwrap_or(200.0) / 255.0;
                let g: f32 = parts[4].parse().unwrap_or(200.0) / 255.0;
                let b: f32 = parts[5].parse().unwrap_or(200.0) / 255.0;
                let op: f32 = parts[6].parse().unwrap_or(0.9);
                let sx: f32 = parts[7].parse().unwrap_or(0.05);
                let sy: f32 = parts[8].parse().unwrap_or(0.05);
                let sz: f32 = parts[9].parse().unwrap_or(0.05);
                let rw: f32 = parts[10].parse().unwrap_or(1.0);
                let rx: f32 = parts[11].parse().unwrap_or(0.0);
                let ry: f32 = parts[12].parse().unwrap_or(0.0);
                let rz: f32 = parts[13].parse().unwrap_or(0.0);
                ([r, g, b], op, vec3(sx, sy, sz), [rw, rx, ry, rz])
            } else {
                (
                    [0.8, 0.8, 0.8],
                    0.9,
                    vec3(0.05, 0.05, 0.05),
                    [1.0, 0.0, 0.0, 0.0],
                )
            };

            splats.push(GaussianSplat {
                position: vec3(x, y, z),
                scale,
                rotation,
                opacity,
                color,
            });
        }

        Ok(Self { splats })
    }

    /// Parses a standard 3DGS PLY header and records splat count
    #[must_use]
    pub fn parse_ply_header(header_text: &str) -> Option<usize> {
        for line in header_text.lines() {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            if tokens.len() == 3 && tokens[0] == "element" && tokens[1] == "vertex" {
                return tokens[2].parse::<usize>().ok();
            }
        }
        None
    }
}

/// Computes rotation quaternion (w, x, y, z) that rotates vector u to vector v
fn quat_from_unit_vectors(u: Vec3, v: Vec3) -> [f32; 4] {
    let dot = u.dot(v);
    if dot >= 0.9999 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    if dot <= -0.9999 {
        let axis = if u.x.abs() < 0.9 {
            u.cross(vec3(1.0, 0.0, 0.0)).normalize()
        } else {
            u.cross(vec3(0.0, 1.0, 0.0)).normalize()
        };
        return [0.0, axis.x, axis.y, axis.z];
    }

    let cross = u.cross(v);
    let s = (2.0 * (1.0 + dot)).sqrt();
    let inv_s = 1.0 / s;
    [0.5 * s, cross.x * inv_s, cross.y * inv_s, cross.z * inv_s]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_gaussian_cloud_from_mesh() {
        let cube = Primitives::create_cube(2.0);
        let cloud = GaussianCloud::from_mesh(&cube, 0.1);

        assert_eq!(cloud.splats.len(), cube.vertices.len());
        let aabb = cloud.compute_aabb();
        assert!(aabb.max.x > 0.9);
        assert!(aabb.min.x < -0.9);
    }

    #[test]
    fn test_gaussian_cloud_depth_sort() {
        let mut cloud = GaussianCloud::new();
        cloud.splats.push(GaussianSplat {
            position: vec3(0.0, 0.0, 5.0),
            ..Default::default()
        });
        cloud.splats.push(GaussianSplat {
            position: vec3(0.0, 0.0, 1.0),
            ..Default::default()
        });
        cloud.splats.push(GaussianSplat {
            position: vec3(0.0, 0.0, 10.0),
            ..Default::default()
        });

        cloud.sort_by_depth(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0));

        // First splat should be the farthest (z = 10.0)
        assert_eq!(cloud.splats[0].position.z, 10.0);
        assert_eq!(cloud.splats[1].position.z, 5.0);
        assert_eq!(cloud.splats[2].position.z, 1.0);
    }

    #[test]
    fn test_gaussian_splat_projection() {
        let mut cloud = GaussianCloud::new();
        cloud.splats.push(GaussianSplat {
            position: vec3(0.0, 0.0, 4.0),
            scale: vec3(0.2, 0.2, 0.2),
            ..Default::default()
        });

        let proj = cloud.evaluate_splat_projection(0, vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0));

        assert!(proj.is_some());
        let (screen_pos, conic) = proj.unwrap();
        assert_eq!(screen_pos, [0.0, 0.0]);
        assert!(conic[0] > 0.0);
    }

    #[test]
    fn test_gaussian_covariance_3d() {
        let splat = GaussianSplat {
            position: vec3(0.0, 0.0, 0.0),
            scale: vec3(0.1, 0.2, 0.3),
            rotation: [1.0, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        let cov = splat.compute_covariance_3d();
        // Since rotation is identity, Sigma = diag(sx^2, sy^2, sz^2)
        assert!((cov[0] - 0.01).abs() < 1e-5); // xx
        assert!(cov[1].abs() < 1e-5); // xy
        assert!(cov[2].abs() < 1e-5); // xz
        assert!((cov[3] - 0.04).abs() < 1e-5); // yy
        assert!(cov[4].abs() < 1e-5); // yz
        assert!((cov[5] - 0.09).abs() < 1e-5); // zz
    }

    #[test]
    fn test_gaussian_ply_roundtrip() {
        let mut cloud = GaussianCloud::new();
        cloud.splats.push(GaussianSplat {
            position: vec3(1.2, 3.4, 5.6),
            scale: vec3(0.1, 0.2, 0.3),
            rotation: [1.0, 0.0, 0.0, 0.0],
            opacity: 0.85,
            color: [1.0, 0.5, 0.2],
        });

        let ply_str = cloud.to_ply();
        assert!(ply_str.contains("element vertex 1"));

        let imported = GaussianCloud::from_ply(&ply_str).expect("Failed to parse PLY");
        assert_eq!(imported.splats.len(), 1);
        let s = &imported.splats[0];
        assert!((s.position.x - 1.2).abs() < 1e-3);
        assert!((s.opacity - 0.85).abs() < 1e-3);
    }
}
