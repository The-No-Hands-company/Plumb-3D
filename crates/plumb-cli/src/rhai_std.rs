//! Extended Rhai 3D/CAD/Organic standard library bindings for `plumb-cli script`.

use core_math::{Mat4, Vec3};
use geo_kernel::cad_features::{
    generate_bolted_flange_solid, generate_fastener_solid, generate_flanged_bracket,
    generate_spur_gear_solid, generate_tslot_nut, BoltedFlangeParams, FastenerParams,
    FlangedBracketParams, SpurGearParams, TSlotNutParams,
};
use geo_kernel::primitives::{create_cube, create_icosphere, create_plane};
use geo_kernel::{merge_meshes, QuadriflowSettings};
use geo_kernel::Mesh;
use rhai::Engine;

pub fn register_extended_rhai_api(engine: &mut Engine, transform_mesh: fn(&mut Mesh, &Mat4)) {
    // Extra Primitives & Parametric CAD
    engine.register_fn("box_xyz", move |w: f64, h: f64, d: f64| -> Mesh {
        let mut m = create_cube(1.0);
        transform_mesh(&mut m, &Mat4::from_scale(Vec3::new(w as f32, h as f32, d as f32)));
        m
    });
    engine.register_fn("plane", |w: f64, d: f64| -> Mesh {
        create_plane(w as f32, d as f32, 1, 1)
    });
    engine.register_fn("icosphere", |r: f64, subdivs: i64| -> Mesh {
        create_icosphere(r as f32, subdivs.clamp(0, 4) as u32)
    });
    engine.register_fn("spur_gear", |teeth: i64, module_m: f64, thickness: f64| -> Mesh {
        generate_spur_gear_solid(&SpurGearParams {
            num_teeth: teeth.clamp(6, 120) as usize,
            module_size: (module_m as f32).max(0.01),
            thickness: (thickness as f32).max(0.01),
            bore_radius: (teeth as f32 * module_m as f32) * 0.15,
        })
    });
    engine.register_fn("fastener", || -> Mesh {
        generate_fastener_solid(&FastenerParams::default())
    });
    engine.register_fn("tslot_nut", || -> Mesh {
        generate_tslot_nut(&TSlotNutParams::default())
    });
    engine.register_fn("flange", |inner_r: f64, outer_r: f64, thickness: f64, holes: i64| -> Mesh {
        generate_bolted_flange_solid(&BoltedFlangeParams {
            outer_radius: outer_r as f32,
            bore_radius: inner_r as f32,
            thickness: thickness as f32,
            bolt_circle_radius: ((inner_r + outer_r) * 0.5) as f32,
            bolt_hole_radius: (outer_r * 0.08) as f32,
            bolt_count: holes.clamp(2, 32) as usize,
        })
    });
    engine.register_fn("bracket", || -> Mesh {
        generate_flanged_bracket(&FlangedBracketParams::default())
    });

    // Full 3D Rotations, Mirrors, Alignment & Merge
    engine.register_fn("rotate_x", move |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_rotation_x((deg as f32).to_radians()));
        out
    });
    engine.register_fn("rotate_z", move |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_rotation_z((deg as f32).to_radians()));
        out
    });
    engine.register_fn("mirror_x", move |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)));
        out
    });
    engine.register_fn("mirror_y", move |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0)));
        out
    });
    engine.register_fn("mirror_z", move |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        transform_mesh(&mut out, &Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0)));
        out
    });
    engine.register_fn("center_origin", move |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        let (mn, mx) = out.bounding_box();
        let c = (mn + mx) * 0.5;
        transform_mesh(&mut out, &Mat4::from_translation(-c));
        out
    });
    engine.register_fn("merge", |a: &mut Mesh, b: Mesh| -> Mesh {
        merge_meshes(&[a.clone(), b])
    });

    // Modifiers, Retopo & Color
    engine.register_fn("solidify", |mesh: &mut Mesh, thickness: f64| -> Mesh {
        let mut out = mesh.clone();
        let _ = out.solidify_shell(&geo_kernel::SolidifySettings {
            thickness: thickness as f32,
            ..Default::default()
        });
        out
    });
    engine.register_fn("quadriflow", |mesh: &mut Mesh, target_quads: i64| -> Mesh {
        let qf = QuadriflowSettings {
            target_quads: target_quads.clamp(64, 50_000) as usize,
            ..Default::default()
        };
        mesh.retopologize_quadriflow(&qf).unwrap_or_else(|_| mesh.clone())
    });
    engine.register_fn("tris_to_quads", |mesh: &mut Mesh| -> Mesh {
        let mut out = mesh.clone();
        let _ = out.triangles_to_quads(45.0, 35.0);
        out
    });
    engine.register_fn("paint_color", |mesh: &mut Mesh, r: f64, g: f64, b: f64| -> Mesh {
        let mut out = mesh.clone();
        let c = [
            (r as f32).clamp(0.0, 1.0),
            (g as f32).clamp(0.0, 1.0),
            (b as f32).clamp(0.0, 1.0),
            1.0,
        ];
        for v in out.vertices.values_mut() {
            v.color = c;
        }
        out
    });
    engine.register_fn("vertex_count", |mesh: &mut Mesh| -> i64 {
        mesh.vertices.len() as i64
    });
    engine.register_fn("face_count", |mesh: &mut Mesh| -> i64 {
        mesh.faces.len() as i64
    });
}
