/// Non-zero GPU object/element picking identifier (`0` is reserved for background).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PickTargetId(u32);

impl PickTargetId {
    /// Creates a `PickTargetId` from a raw `u32`, returning `None` for `0` (background).
    #[must_use]
    pub const fn from_raw(raw: u32) -> Option<Self> {
        if raw == 0 {
            return None;
        }
        Some(Self(raw))
    }

    /// Returns the underlying `u32` ID (`>= 1`).
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// WGSL shader for offscreen `R32Uint` GPU ID-buffer picking.
pub const ID_PICK_WGSL: &str = r#"
struct PickUniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    target_id: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
};

@group(0) @binding(0)
var<uniform> u_pick: PickUniforms;

struct VertexIn {
    @location(0) position: vec3<f32>,
};

@vertex
fn vs_main(in: VertexIn) -> @builtin(position) vec4<f32> {
    return u_pick.view_proj * u_pick.model * vec4<f32>(in.position, 1.0);
}

@fragment
fn fs_main() -> @location(0) u32 {
    return u_pick.target_id;
}
"#;

/// Decodes a pixel from a mapped `R32Uint` readback buffer, respecting `wgpu`
/// `padded_bytes_per_row` alignment (`256`-byte multiple).
#[must_use]
pub fn decode_pick_pixel_r32uint(
    bytes: &[u8],
    width: u32,
    height: u32,
    padded_bytes_per_row: u32,
    x: u32,
    y: u32,
) -> Option<PickTargetId> {
    if x >= width || y >= height {
        return None;
    }
    let row_offset = (y as usize).checked_mul(padded_bytes_per_row as usize)?;
    let col_offset = (x as usize).checked_mul(4)?;
    let idx = row_offset.checked_add(col_offset)?;
    let slice = bytes.get(idx..idx + 4)?;
    let raw = u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
    PickTargetId::from_raw(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_pick_pixel_r32uint_when_padded_row_should_return_target_id() {
        let width = 4_u32;
        let height = 2_u32;
        let padded_bpr = 256_u32;
        let mut buf = vec![0_u8; (padded_bpr * height) as usize];

        let target = 42_u32.to_le_bytes();
        let offset = padded_bpr as usize + 2 * 4;
        buf[offset..offset + 4].copy_from_slice(&target);

        assert_eq!(
            decode_pick_pixel_r32uint(&buf, width, height, padded_bpr, 2, 1),
            PickTargetId::from_raw(42)
        );
        assert_eq!(
            decode_pick_pixel_r32uint(&buf, width, height, padded_bpr, 0, 0),
            None
        );
        assert_eq!(
            decode_pick_pixel_r32uint(&buf, width, height, padded_bpr, 9, 0),
            None
        );
    }
}
