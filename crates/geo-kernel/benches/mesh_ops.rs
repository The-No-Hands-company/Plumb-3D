use core_math::{Mat4, Vec3};
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::{compute_mass_properties, MaterialDensity};
use geo_kernel::modifiers::generate::bevel::BevelModifier;
use geo_kernel::modifiers::topology::{MirrorAxis, MirrorModifier};
use geo_kernel::modifiers::ModifierStack;
use geo_kernel::modifiers::deform::skin::SkinBone;
use geo_kernel::rigging_parallel::build_gpu_dual_quats;
use geo_kernel::{CatmullClarkModifier, EdgeKey, Mesh, Primitives};

fn bench_mesh_ops(c: &mut Criterion) {
    c.bench_function("create_uv_sphere_32x16", |b| {
        b.iter(|| Primitives::create_uv_sphere(black_box(1.0), 32, 16))
    });

    let sphere = Primitives::create_uv_sphere(1.5, 32, 16);
    c.bench_function("compute_mass_properties_sphere", |b| {
        b.iter(|| compute_mass_properties(black_box(&sphere), MaterialDensity::Aluminum6061))
    });

    c.bench_function("certified_mass_properties_sphere", |b| {
        b.iter(|| black_box(&sphere).compute_certified_mass_properties())
    });

    let cube = Primitives::create_cube(2.0);
    let all_edges: Vec<EdgeKey> = cube.edges.keys().collect();
    c.bench_function("bevel_edges_miter_cube", |b| {
        b.iter(|| {
            let mut m = cube.clone();
            let _ = m.bevel_edges_miter(black_box(&all_edges), 0.15, 2);
        })
    });

    let mut cube_b = Primitives::create_cube(2.0);
    for v in cube_b.vertices.values_mut() {
        v.position.x += 0.75;
    }
    cube_b.update_normals();
    c.bench_function("boolean_union_cubes", |b| {
        b.iter(|| cube.boolean(black_box(&cube_b), BooleanOp::Union))
    });

    c.bench_function("modifier_stack_recompute_bevel_mirror_subdiv", |b| {
        b.iter(|| {
            let mut stack = ModifierStack::new();
            stack.add_modifier(Box::new(BevelModifier::new(0.1)));
            stack.add_modifier(Box::new(MirrorModifier::new(MirrorAxis::X)));
            stack.add_modifier(Box::new(CatmullClarkModifier::new(1)));
            let _ = stack.evaluate(black_box(&cube));
        })
    });

    let bones: Vec<SkinBone> = (0..128)
        .map(|i| {
            SkinBone::new(
                format!("bone_{i}"),
                Mat4::IDENTITY,
                Mat4::from_translation(Vec3::new(i as f32 * 0.1, 0.0, 0.0)),
            )
        })
        .collect();
    c.bench_function("parallel_dqs_128_bones", |b| {
        b.iter(|| build_gpu_dual_quats(black_box(&bones)))
    });

    c.bench_function("step_export_roundtrip_cube", |b| {
        b.iter(|| {
            let mut buf = Vec::with_capacity(4096);
            let _ = black_box(&cube).export_step(&mut buf, "BenchCube");
            if let Ok(s) = std::str::from_utf8(&buf) {
                let _ = Mesh::from_step_str(s);
            }
        })
    });
}

criterion_group!(benches, bench_mesh_ops);
criterion_main!(benches);
