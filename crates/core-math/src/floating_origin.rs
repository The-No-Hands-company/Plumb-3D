//! Camera-relative (`f64` -> `f32`) floating-origin helpers (Blueprint L0 / Rendering).
//!
//! Subtracts the camera origin in `f64` before casting to `f32` GPU buffers so large-scale
//! industrial/architectural scenes far from the world origin never suffer vertex swimming.

use crate::Vec3;

/// Converts a double-precision world-space point into a camera-relative `f32` position.
#[inline]
#[must_use]
pub fn to_camera_relative_f32(world_pos: [f64; 3], camera_eye: [f64; 3]) -> Vec3 {
    Vec3::new(
        (world_pos[0] - camera_eye[0]) as f32,
        (world_pos[1] - camera_eye[1]) as f32,
        (world_pos[2] - camera_eye[2]) as f32,
    )
}

/// Batch-converts double-precision world positions into camera-relative `f32` positions
/// into a reusable `out` scratch buffer (zero per-frame allocations).
pub fn batch_to_camera_relative_f32(
    world_positions: &[[f64; 3]],
    camera_eye: [f64; 3],
    out: &mut Vec<Vec3>,
) {
    out.clear();
    out.reserve(world_positions.len());
    for &p in world_positions {
        out.push(to_camera_relative_f32(p, camera_eye));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_camera_relative_f32_when_far_from_origin_should_preserve_millimeter_precision() {
        let eye = [1_000_000.0_f64, 0.0, 0.0];
        let pt = [1_000_000.001_f64, 0.0, 0.0];
        let rel = to_camera_relative_f32(pt, eye);
        assert!((rel.x - 0.001).abs() < 1e-6);
    }
}
