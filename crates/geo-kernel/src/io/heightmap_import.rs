use crate::mesh::{Mesh, MeshError, VertexKey};
use core_math::{Vec2, Vec3};

/// Builds a displaced quad-grid terrain/relief `Mesh` from RGBA8 heightmap pixels.
///
/// Luminance `(0.299R + 0.587G + 0.114B) / 255` maps linearly to `0.0..=max_height`.
#[must_use = "handle or propagate the result"]
pub fn mesh_from_heightmap_rgba(
    img_width: u32,
    img_height: u32,
    rgba: &[u8],
    world_size: f32,
    max_height: f32,
    max_grid: u32,
) -> Result<Mesh, MeshError> {
    if img_width < 2 || img_height < 2 {
        return Err(MeshError::InvariantFailed(
            "Heightmap dimensions must be at least 2x2".into(),
        ));
    }
    let expected = (img_width as usize) * (img_height as usize) * 4;
    if rgba.len() < expected {
        return Err(MeshError::InvariantFailed(
            "Heightmap RGBA buffer shorter than width*height*4".into(),
        ));
    }
    let size = if world_size.is_finite() {
        world_size.clamp(0.1, 500.0)
    } else {
        4.0
    };
    let amp = if max_height.is_finite() {
        max_height.clamp(-100.0, 100.0)
    } else {
        1.0
    };
    let cap = max_grid.clamp(4, 256);
    let gx = img_width.min(cap);
    let gz = img_height.min(cap);

    let mut mesh = Mesh::new();
    let mut grid: Vec<VertexKey> = Vec::with_capacity((gx * gz) as usize);

    for iz in 0..gz {
        let v_frac = iz as f32 / (gz - 1) as f32;
        let py = ((v_frac * (img_height - 1) as f32).round() as u32).min(img_height - 1);
        for ix in 0..gx {
            let u_frac = ix as f32 / (gx - 1) as f32;
            let px = ((u_frac * (img_width - 1) as f32).round() as u32).min(img_width - 1);
            let idx = ((py * img_width + px) * 4) as usize;
            let lum = (0.299 * rgba[idx] as f32
                + 0.587 * rgba[idx + 1] as f32
                + 0.114 * rgba[idx + 2] as f32)
                / 255.0;
            let pos = Vec3::new((u_frac - 0.5) * size, lum * amp, (v_frac - 0.5) * size);
            let vk = mesh.add_vertex_with_uv(pos, Vec2::new(u_frac, 1.0 - v_frac));
            grid.push(vk);
        }
    }

    for iz in 0..(gz - 1) {
        for ix in 0..(gx - 1) {
            let i00 = (iz * gx + ix) as usize;
            let i10 = (iz * gx + ix + 1) as usize;
            let i11 = ((iz + 1) * gx + ix + 1) as usize;
            let i01 = ((iz + 1) * gx + ix) as usize;
            let _ = mesh.add_face_unlinked(&[grid[i00], grid[i01], grid[i11], grid[i10]]);
        }
    }

    mesh.finalize_boundary_links();
    mesh.update_normals();
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mesh_from_heightmap_rgba_when_valid_grid_should_displace_y() {
        let rgba = vec![
            0, 0, 0, 255, //
            255, 255, 255, 255, //
            0, 0, 0, 255, //
            255, 255, 255, 255, //
        ];
        let mesh = mesh_from_heightmap_rgba(2, 2, &rgba, 2.0, 1.5, 64).expect("heightmap");
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.faces.len(), 1);
        let max_y = mesh
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(0.0_f32, f32::max);
        assert!((max_y - 1.5).abs() < 1e-4);
    }
}
