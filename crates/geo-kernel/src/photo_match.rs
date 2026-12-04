//! Photo-Match Vanishing-Point Camera Projection Solver (fSpy Style).
//!
//! Solves focal length, vertical FOV, and 3D camera orientation from two
//! orthogonal vanishing points in a 2D reference image.

use core_math::{Mat3, Vec2, Vec3};

/// Solved perspective camera parameters from a 2-vanishing-point calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoMatchResult {
    pub focal_length_px: f32,
    pub fov_y_radians: f32,
    pub fov_y_degrees: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub rotation_matrix: Mat3,
}

/// Computes the 2D intersection of lines `(p1, p2)` and `(p3, p4)`.
#[must_use]
pub fn intersect_lines_2d(p1: Vec2, p2: Vec2, p3: Vec2, p4: Vec2) -> Option<Vec2> {
    let d1 = p2 - p1;
    let d2 = p4 - p3;
    let denom = d1.x * d2.y - d1.y * d2.x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = ((p3.x - p1.x) * d2.y - (p3.y - p1.y) * d2.x) / denom;
    Some(p1 + d1 * t)
}

/// Solves focal length, vertical FOV, and camera orientation from two orthogonal
/// vanishing points `vp1` (X axis) and `vp2` (Z axis) in pixel coordinates.
#[must_use = "handle or propagate the result"]
pub fn solve_two_vanishing_point_camera(
    vp1: Vec2,
    vp2: Vec2,
    image_size: Vec2,
) -> Result<PhotoMatchResult, String> {
    if image_size.x <= 1.0 || image_size.y <= 1.0 {
        return Err("Image dimensions must be positive.".to_string());
    }
    let principal = image_size * 0.5;
    let u1 = Vec2::new(vp1.x - principal.x, principal.y - vp1.y);
    let u2 = Vec2::new(vp2.x - principal.x, principal.y - vp2.y);

    let f_sq = -u1.dot(u2);
    if f_sq <= 1.0 {
        return Err(
            "Vanishing points are not compatible with a valid perspective focal length (need opposite sides of principal point)."
                .to_string(),
        );
    }
    let f = f_sq.sqrt();
    let fov_y_radians = 2.0 * (image_size.y * 0.5 / f).atan();
    let fov_y_degrees = fov_y_radians.to_degrees();

    let x_cam = Vec3::new(u1.x, u1.y, -f).normalize();
    let z_cam = Vec3::new(u2.x, u2.y, -f).normalize();
    let mut y_cam = z_cam.cross(x_cam).normalize_or_zero();
    if y_cam.y < 0.0 {
        y_cam = -y_cam;
    }
    let x_ortho = y_cam.cross(z_cam).normalize_or_zero();
    let rotation_matrix = Mat3::from_cols(x_ortho, y_cam, z_cam);

    // Derive orbit yaw & pitch looking back along world forward
    let forward = rotation_matrix * Vec3::NEG_Z;
    let pitch = (-forward.y).clamp(-1.0, 1.0).asin();
    let yaw = forward.x.atan2(forward.z);

    Ok(PhotoMatchResult {
        focal_length_px: f,
        fov_y_radians,
        fov_y_degrees,
        yaw,
        pitch,
        rotation_matrix,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fspy_two_vp_solver_recovers_fov_and_orthonormal_basis() {
        let img = Vec2::new(1920.0, 1080.0);
        // Symmetric 45-deg vanishing points at f = 960px -> u1=(-960, 0), u2=(960, 0)
        let vp1 = Vec2::new(0.0, 540.0);
        let vp2 = Vec2::new(1920.0, 540.0);
        let res = solve_two_vanishing_point_camera(vp1, vp2, img).unwrap();
        assert!((res.focal_length_px - 960.0).abs() < 1e-3);
        assert!(res.fov_y_degrees > 50.0 && res.fov_y_degrees < 70.0);
        let det = res.rotation_matrix.determinant();
        assert!((det - 1.0).abs() < 1e-3);
    }

    #[test]
    fn test_intersect_lines_2d() {
        let hit = intersect_lines_2d(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
            Vec2::new(10.0, 0.0),
        )
        .unwrap();
        assert!((hit - Vec2::new(5.0, 5.0)).length() < 1e-4);
    }
}
