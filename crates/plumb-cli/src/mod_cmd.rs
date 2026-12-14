//! One-shot mesh finishing pipeline (`plumb-cli mod <in> ... --out <out>`).

use core_math::{Mat4, Vec3};
use geo_kernel::subdivision::CatmullClarkModifier;
use geo_kernel::Mesh;

/// UV unwrapping mode for `plumb-cli mod`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UvMode {
    Smart,
    Box,
}

/// Finishing operations applied sequentially to an input mesh.
#[derive(Default)]
pub struct ModOptions {
    pub bevel_width: Option<f32>,
    pub bevel_segments: usize,
    pub subd_levels: u32,
    pub voxel_remesh: Option<f32>,
    pub decimate_ratio: Option<f32>,
    pub uv_mode: Option<UvMode>,
    pub ground_y0: bool,
}

/// Executes the requested modeling/finishing pipeline on `mesh`.
pub fn apply_mod_pipeline(mesh: &Mesh, opts: &ModOptions) -> Result<Mesh, String> {
    let mut out = mesh.clone();

    if let Some(w) = opts.bevel_width {
        let edges: Vec<_> = out.edges.keys().collect();
        out.bevel_edges_miter(&edges, w.max(0.001), opts.bevel_segments.max(1))
            .map_err(|e| format!("Bevel error: {e:?}"))?;
    }

    for _ in 0..opts.subd_levels.min(4) {
        out = CatmullClarkModifier::subdivide_once(&out)
            .map_err(|e| format!("Subdivide error: {e:?}"))?;
    }

    if let Some(voxel) = opts.voxel_remesh {
        out = out
            .voxel_remesh(voxel.max(0.01))
            .map_err(|e| format!("Voxel remesh error: {e:?}"))?;
    }

    if let Some(ratio) = opts.decimate_ratio {
        out = out
            .decimate(ratio.clamp(0.02, 1.0))
            .map_err(|e| format!("Decimate error: {e:?}"))?;
    }

    match opts.uv_mode {
        Some(UvMode::Smart) => out.smart_uv_project(66.0, 0.02),
        Some(UvMode::Box) => out.generate_box_uv(),
        None => {}
    }

    if opts.ground_y0 {
        let min_y = out
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::MAX, f32::min);
        if min_y.is_finite() {
            let mat = Mat4::from_translation(Vec3::new(0.0, -min_y, 0.0));
            for v in out.vertices.values_mut() {
                v.position = mat.transform_point3(v.position);
            }
            let _ = out.recalculate_face_normals(false);
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_apply_mod_pipeline_should_bevel_subdivide_and_uv() {
        let cube = create_cube(1.0);
        let res = apply_mod_pipeline(
            &cube,
            &ModOptions {
                bevel_width: Some(0.04),
                bevel_segments: 1,
                subd_levels: 1,
                uv_mode: Some(UvMode::Smart),
                ground_y0: true,
                ..Default::default()
            },
        );
        assert!(res.is_ok());
        let out = res.unwrap_or_else(|_| Mesh::new());
        assert!(out.face_count() > 24);
    }
}
