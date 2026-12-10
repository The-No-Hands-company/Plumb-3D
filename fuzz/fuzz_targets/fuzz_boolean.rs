#![no_main]

use core_math::Vec3;
use geo_kernel::{BooleanOp, Primitives};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 7 {
        return;
    }
    let op = match data[0] % 3 {
        0 => BooleanOp::Union,
        1 => BooleanOp::Difference,
        _ => BooleanOp::Intersection,
    };
    let dx = (data[1] as f32 / 255.0) * 2.0 - 1.0;
    let dy = (data[2] as f32 / 255.0) * 2.0 - 1.0;
    let dz = (data[3] as f32 / 255.0) * 2.0 - 1.0;
    let scale = 0.2 + (data[4] as f32 / 255.0) * 1.5;

    let a = Primitives::create_cube(1.0);
    let mut b = Primitives::create_cube(scale);
    let offset = Vec3::new(dx, dy, dz);
    for v in b.vertices.values_mut() {
        v.position += offset;
    }
    let _ = a.boolean(&b, op);
});
