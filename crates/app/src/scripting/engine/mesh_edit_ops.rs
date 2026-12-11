//! Mesh editing, UV, primitive, and array bindings for the Rhai scripting engine.

use core_math::Vec3;
use geo_kernel::{
    merge_meshes,
    modifiers::{BevelModifier, Modifier, SmoothModifier},
    NgonMethod, QuadMethod, Mesh, Primitives,
};
use rhai::Engine;

pub fn register(engine: &mut Engine) {
    // ── Mesh Editing ─────────────────────────────────────────────────────────
    engine.register_fn("recalculate_normals", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        m.update_normals();
        m
    });

    engine.register_fn("triangulate", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        let fks: Vec<_> = m.faces.keys().collect();
        let _ = m.triangulate_faces(&fks, QuadMethod::Beauty, NgonMethod::Beauty, 4);
        m.update_normals();
        m
    });

    engine.register_fn("smooth", |mesh: &mut Mesh, iterations: i64, factor: f64| -> Mesh {
        let modifier = SmoothModifier::new(factor as f32, iterations.clamp(1, 20) as u32);
        modifier.apply(mesh).unwrap_or_else(|_| mesh.clone())
    });

    engine.register_fn("bevel_edges", |mesh: &mut Mesh, width: f64| -> Mesh {
        let modifier = BevelModifier::new(width as f32);
        modifier.apply(mesh).unwrap_or_else(|_| mesh.clone())
    });

    engine.register_fn("merge", |a: &mut Mesh, b: Mesh| -> Mesh {
        merge_meshes(&[a.clone(), b])
    });

    engine.register_fn("clean_geometry", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        let _ = m.clean_degenerate_geometry(1e-6, 1e-5);
        m
    });

    // ── UV Operations ────────────────────────────────────────────────────────
    engine.register_fn("project_uv_planar", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        let mut min_x = f32::MAX;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_z = f32::MAX;
        let mut max_z = f32::NEG_INFINITY;
        for (_, v) in &m.vertices {
            min_x = min_x.min(v.position.x); max_x = max_x.max(v.position.x);
            min_z = min_z.min(v.position.z); max_z = max_z.max(v.position.z);
        }
        let range_x = (max_x - min_x).max(1e-6);
        let range_z = (max_z - min_z).max(1e-6);
        for (_, v) in m.vertices.iter_mut() {
            v.uv.x = (v.position.x - min_x) / range_x;
            v.uv.y = (v.position.z - min_z) / range_z;
        }
        m
    });

    engine.register_fn("snap_uv_pixels", |mesh: &mut Mesh, resolution: i64| -> Mesh {
        let mut m = mesh.clone();
        m.snap_uv_to_pixels(resolution.clamp(1, 16384) as u32);
        m
    });

    engine.register_fn("get_uv", |mesh: &mut Mesh, vert_idx: i64| -> rhai::Array {
        let vk = mesh.vertices.keys().nth(vert_idx.max(0) as usize);
        if let Some(vk) = vk {
            if let Some(v) = mesh.vertices.get(vk) {
                return vec![
                    rhai::Dynamic::from(v.uv.x as f64),
                    rhai::Dynamic::from(v.uv.y as f64),
                ];
            }
        }
        vec![rhai::Dynamic::from(0.0_f64), rhai::Dynamic::from(0.0_f64)]
    });

    // ── Primitive Helpers ────────────────────────────────────────────────────
    engine.register_fn("create_capsule", |radius: f64, height: f64, segs: i64| -> Mesh {
        let s = segs.clamp(4, 64) as u32;
        Primitives::create_capsule(radius as f32, height as f32, s, (s / 2).max(4))
    });

    engine.register_fn("create_arrow", |length: f64, shaft_r: f64, head_r: f64| -> Mesh {
        let l = length as f32;
        let sr = shaft_r as f32;
        let hr = head_r as f32;
        let shaft = Primitives::create_cylinder(sr, l * 0.7, 12);
        let mut head = Primitives::create_cone(hr, l * 0.3, 12);
        for (_, v) in head.vertices.iter_mut() {
            v.position.y += l * 0.35;
        }
        merge_meshes(&[shaft, head])
    });

    // ── Array / Repeat ───────────────────────────────────────────────────────
    engine.register_fn(
        "array_linear",
        |mesh: &mut Mesh, count: i64, dx: f64, dy: f64, dz: f64| -> Mesh {
            let n = count.clamp(1, 256) as usize;
            let step = Vec3::new(dx as f32, dy as f32, dz as f32);
            let copies: Vec<Mesh> = (0..n)
                .map(|i| {
                    let mut copy = mesh.clone();
                    let offset = step * i as f32;
                    for (_, v) in copy.vertices.iter_mut() {
                        v.position += offset;
                    }
                    copy
                })
                .collect();
            merge_meshes(&copies)
        },
    );

    engine.register_fn("array_radial", |mesh: &mut Mesh, count: i64, radius: f64| -> Mesh {
        use std::f32::consts::TAU;
        let n = count.clamp(1, 256) as usize;
        let r = radius as f32;
        let copies: Vec<Mesh> = (0..n)
            .map(|i| {
                let angle = TAU * i as f32 / n as f32;
                let mut copy = mesh.clone();
                let (sin, cos) = (angle.sin(), angle.cos());
                for (_, v) in copy.vertices.iter_mut() {
                    let ox = v.position.x;
                    let oz = v.position.z;
                    v.position.x = ox * cos - oz * sin + r * cos;
                    v.position.z = ox * sin + oz * cos + r * sin;
                }
                copy
            })
            .collect();
        merge_meshes(&copies)
    });

    // ── Export Shortcuts ─────────────────────────────────────────────────────
    engine.register_fn("to_stl_bytes", |mesh: &mut Mesh| -> rhai::Blob {
        mesh.to_stl_binary()
    });

    engine.register_fn("to_obj_string", |mesh: &mut Mesh| -> String {
        mesh.to_obj("mesh")
    });
}
