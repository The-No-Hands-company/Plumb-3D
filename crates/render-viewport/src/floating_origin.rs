use bytemuck::Pod;
use core_math::{batch_to_camera_relative_f32, Vec3};

/// Persistent scratch arena for zero-allocation per-frame `f64 -> f32`
/// camera-relative (floating-origin) vertex uploads.
#[derive(Debug, Default)]
pub struct FloatingOriginScratch {
    positions_f32: Vec<Vec3>,
}

impl FloatingOriginScratch {
    /// Creates an empty scratch buffer with pre-allocated vertex capacity.
    #[must_use]
    pub fn with_capacity(vertex_capacity: usize) -> Self {
        Self {
            positions_f32: Vec::with_capacity(vertex_capacity),
        }
    }

    /// Converts `f64` world-space positions into camera-relative `f32` positions,
    /// reusing internal heap capacity without per-frame allocations.
    #[must_use]
    pub fn prepare_camera_relative(
        &mut self,
        world_positions: &[[f64; 3]],
        camera_eye: [f64; 3],
    ) -> &[Vec3] {
        self.positions_f32.clear();
        batch_to_camera_relative_f32(world_positions, camera_eye, &mut self.positions_f32);
        &self.positions_f32
    }
}

/// Streams a contiguous dirty slice of `Pod` elements into an existing `wgpu::Buffer`
/// at `element_offset` using zero-copy `bytemuck::cast_slice`.
pub fn stream_dirty_slice<T: Pod>(
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    element_offset: usize,
    data: &[T],
) {
    if data.is_empty() {
        return;
    }
    let byte_offset = (element_offset * std::mem::size_of::<T>()) as u64;
    queue.write_buffer(buffer, byte_offset, bytemuck::cast_slice(data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_floating_origin_scratch_when_far_from_origin_should_preserve_precision() {
        let mut scratch = FloatingOriginScratch::with_capacity(4);
        let cam = [10_000_000.0_f64, 0.0, 0.0];
        let pts = [
            [10_000_000.25_f64, 1.5, -2.0],
            [10_000_001.0_f64, 0.0, 0.0],
        ];

        let rel = scratch.prepare_camera_relative(&pts, cam);
        assert_eq!(rel.len(), 2);
        assert!((rel[0].x - 0.25).abs() < 1e-6);
        assert!((rel[0].y - 1.5).abs() < 1e-6);
        assert!((rel[1].x - 1.0).abs() < 1e-6);
    }
}
