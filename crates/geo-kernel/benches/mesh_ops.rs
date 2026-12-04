use criterion::{black_box, criterion_group, criterion_main, Criterion};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_audit::{compute_mass_properties, MaterialDensity};
use geo_kernel::{EdgeKey, Primitives};

fn bench_mesh_ops(c: &mut Criterion) {
    c.bench_function("create_uv_sphere_32x16", |b| {
        b.iter(|| Primitives::create_uv_sphere(black_box(1.0), 32, 16))
    });

    let sphere = Primitives::create_uv_sphere(1.5, 32, 16);
    c.bench_function("compute_mass_properties_sphere", |b| {
        b.iter(|| compute_mass_properties(black_box(&sphere), MaterialDensity::Aluminum6061))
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
}

criterion_group!(benches, bench_mesh_ops);
criterion_main!(benches);
