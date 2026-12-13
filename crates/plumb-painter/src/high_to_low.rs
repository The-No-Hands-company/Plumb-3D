//! High-poly to low-poly cage normal baking using `geo_kernel::Mesh::bake_normal_map_high_to_low`.

use std::path::Path;

use geo_kernel::{Mesh, PaintTexture};

/// Loads a high-poly source mesh from disk (`.obj`, `.glb`, `.stl`).
pub fn load_high_poly_mesh(path: &Path) -> Result<Mesh, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "obj" => {
            let text = std::fs::read_to_string(path)
                .map_err(|err| format!("Failed to read OBJ {}: {err}", path.display()))?;
            Mesh::from_obj(&text).map_err(|err| format!("Failed to parse OBJ: {err}"))
        }
        "stl" => {
            let bytes = std::fs::read(path)
                .map_err(|err| format!("Failed to read STL {}: {err}", path.display()))?;
            Mesh::from_stl(&bytes).map_err(|err| format!("Failed to parse STL: {err}"))
        }
        "glb" => {
            let bytes = std::fs::read(path)
                .map_err(|err| format!("Failed to read GLB {}: {err}", path.display()))?;
            Mesh::from_glb(&bytes).map_err(|err| format!("Failed to parse GLB: {err}"))
        }
        other => Err(format!("Unsupported high-poly format '.{other}' (use .obj, .stl, or .glb)")),
    }
}

/// Bakes a high-poly normal map onto `low_mesh`'s UVs within `cage_distance`.
#[must_use]
pub fn bake_high_to_low_normal_texture(
    low_mesh: &Mesh,
    high_mesh: &Mesh,
    size: u32,
    cage_distance: f32,
    dilation: u32,
) -> PaintTexture {
    let safe_size = size.clamp(64, 4096);
    let raw = low_mesh.bake_normal_map_high_to_low(
        high_mesh,
        safe_size,
        safe_size,
        cage_distance.max(0.01),
        dilation.min(16),
    );
    let mut data = Vec::with_capacity((safe_size * safe_size) as usize);
    for &chunk in raw.as_chunks::<4>().0 {
        data.push(chunk);
    }
    PaintTexture {
        width: safe_size as usize,
        height: safe_size as usize,
        data,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_bake_high_to_low_when_identical_cubes_should_return_opaque_normal_map() {
        let mut low = create_cube(1.0);
        low.generate_box_uv();
        let high = create_cube(1.0);
        let tex = bake_high_to_low_normal_texture(&low, &high, 64, 0.5, 4);
        assert_eq!(tex.width, 64);
        assert_eq!(tex.height, 64);
        assert_eq!(tex.data.len(), 64 * 64);
    }
}
