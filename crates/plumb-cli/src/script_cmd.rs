//! Headless Rhai 3D procedural art runner (`plumb-cli script <art.rhai> --out <prop.glb>`).

use core_math::{Mat4, Vec3};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::primitives::{
    create_cone, create_cube, create_cylinder, create_torus, create_uv_sphere,
};
use geo_kernel::subdivision::CatmullClarkModifier;
use geo_kernel::Mesh;
use rhai::{Engine, Scope};

fn transform_mesh(mesh: &mut Mesh, mat: &Mat4) {
    for v in mesh.vertices.values_mut() {
        v.position = mat.transform_point3(v.position);
    }
    let _ = mesh.recalculate_face_normals(false);
}

/// Builds a headless Rhai `Engine` registered with 3D primitives, CSG booleans,
/// transforms, modifiers, and UV unwrapping for AI-authored 3D art scripts.
#[must_use]
pub fn create_headless_art_engine() -> Engine {
    let mut engine = Engine::new();
    engine.register_type_with_name::<Mesh>("Mesh");

    // Primitives
    engine.register_fn("cube", |size: f64| -> Mesh { create_cube(size as f32) });
    engine.register_fn("sphere", |radius: f64, segs: i64| -> Mesh {
        let s = segs.clamp(6, 64) as u32;
        create_uv_sphere(radius as f32, s, s)
    });
    engine.register_fn("cylinder", |r: f64, h: f64, segs: i64| -> Mesh {
        create_cylinder(r as f32, h as f32, segs.clamp(6, 64) as u32)
    });
    engine.register_fn("cone", |r: f64, h: f64, segs: i64| -> Mesh {
        create_cone(r as f32, h as f32, segs.clamp(6, 64) as u32)
    });
    engine.register_fn("torus", |major: f64, minor: f64, segs: i64| -> Mesh {
        let s = segs.clamp(6, 64) as u32;
        create_torus(major as f32, minor as f32, s, s / 2 + 4)
    });

    // Transforms
    engine.register_fn("translate", |mesh: &mut Mesh, x: f64, y: f64, z: f64| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_translation(Vec3::new(x as f32, y as f32, z as f32)));
        out
    });
    engine.register_fn("scale", |mesh: &mut Mesh, x: f64, y: f64, z: f64| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_scale(Vec3::new(x as f32, y as f32, z as f32)));
        out
    });
    engine.register_fn("rotate_y", |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_rotation_y((deg as f32).to_radians()));
        out
    });
    engine.register_fn("ground", |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        let min_y = out
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::MAX, f32::min);
        if min_y.is_finite() {
            transform_mesh(&mut out, &Mat4::from_translation(Vec3::new(0.0, -min_y, 0.0)));
        }
        out
    });

    // CSG Booleans + Overloaded Operators (+, -, &)
    engine.register_fn("union", |a: &mut Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Union).unwrap_or_else(|_| a.clone())
    });
    engine.register_fn("diff", |a: &mut Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Difference).unwrap_or_else(|_| a.clone())
    });
    engine.register_fn("intersect", |a: &mut Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Intersection).unwrap_or_else(|_| a.clone())
    });
    engine.register_fn("+", |a: Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Union).unwrap_or(a)
    });
    engine.register_fn("-", |a: Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Difference).unwrap_or(a)
    });
    engine.register_fn("&", |a: Mesh, b: Mesh| -> Mesh {
        a.boolean(&b, BooleanOp::Intersection).unwrap_or(a)
    });

    // Modeling, Subdivision, Remeshing & UVs
    engine.register_fn("bevel", |mesh: &mut Mesh, width: f64, segs: i64| -> Mesh {
        let mut out = mesh.clone();
        let edges: Vec<_> = out.edges.keys().collect();
        let _ = out.bevel_edges_miter(&edges, width as f32, segs.clamp(1, 4) as usize);
        out
    });
    engine.register_fn("subdivide", |mesh: &mut Mesh, levels: i64| -> Mesh {
        let mut out = mesh.clone();
        for _ in 0..levels.clamp(0, 3) {
            if let Ok(sub) = CatmullClarkModifier::subdivide_once(&out) {
                out = sub;
            }
        }
        out
    });
    engine.register_fn("remesh", |mesh: &mut Mesh, voxel: f64| -> Mesh {
        mesh.voxel_remesh((voxel as f32).max(0.01))
            .unwrap_or_else(|_| mesh.clone())
    });
    engine.register_fn("decimate", |mesh: &mut Mesh, ratio: f64| -> Mesh {
        mesh.decimate((ratio as f32).clamp(0.05, 1.0))
            .unwrap_or_else(|_| mesh.clone())
    });
    engine.register_fn("smart_uv", |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        out.smart_uv_project(66.0, 0.02);
        out
    });
    engine.register_fn("box_uv", |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        out.generate_box_uv();
        out
    });

    crate::rhai_std::register_extended_rhai_api(&mut engine, transform_mesh);

    engine
}

/// Evaluates a `.rhai` source string on a 16 MB stack and returns the resulting `Mesh`.
pub fn evaluate_art_script(source: &str) -> Result<Mesh, String> {
    let src = source.to_string();
    let handle = std::thread::Builder::new()
        .name("plumb_cli_rhai".to_string())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || {
            let engine = create_headless_art_engine();
            let mut scope = Scope::new();
            engine
                .eval_with_scope::<Mesh>(&mut scope, &src)
                .map_err(|e| format!("Rhai script error: {e}"))
        })
        .map_err(|e| format!("Failed to spawn Rhai thread: {e}"))?;
    handle
        .join()
        .map_err(|_| "Rhai script execution panicked".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_art_script_should_build_csg_and_uv_mesh() {
        let src = r#"
            let body = cube(1.4);
            let hole = cylinder(0.35, 2.0, 8);
            (body - hole).smart_uv().ground()
        "#;
        let mesh = evaluate_art_script(src);
        assert!(mesh.is_ok());
        let m = mesh.unwrap_or_else(|_| Mesh::new());
        assert!(m.face_count() > 6);
    }
}
