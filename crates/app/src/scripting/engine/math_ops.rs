//! Math utility and noise bindings for the Rhai scripting engine.

use rhai::Engine;

pub fn register(engine: &mut Engine) {
    // ── Scalar math helpers ──────────────────────────────────────────────────
    engine.register_fn("lerp", |a: f64, b: f64, t: f64| -> f64 { a + (b - a) * t });
    engine.register_fn("smoothstep", |edge0: f64, edge1: f64, x: f64| -> f64 {
        let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    });
    engine.register_fn("remap", |val: f64, in_lo: f64, in_hi: f64, out_lo: f64, out_hi: f64| -> f64 {
        let t = (val - in_lo) / (in_hi - in_lo).max(1e-12);
        out_lo + t * (out_hi - out_lo)
    });
    engine.register_fn("clamp_f", |val: f64, lo: f64, hi: f64| -> f64 { val.clamp(lo, hi) });
    engine.register_fn("sign_f", |val: f64| -> f64 { val.signum() });
    engine.register_fn("fract", |val: f64| -> f64 { val.fract() });
    engine.register_fn("pow_f", |base: f64, exp: f64| -> f64 { base.powf(exp) });
    engine.register_fn("log_f", |val: f64, base: f64| -> f64 { val.log(base) });
    engine.register_fn("deg_to_rad", |deg: f64| -> f64 { deg.to_radians() });
    engine.register_fn("rad_to_deg", |rad: f64| -> f64 { rad.to_degrees() });
    engine.register_fn("mix", |a: f64, b: f64, t: f64| -> f64 { a * (1.0 - t) + b * t });
    engine.register_fn("step", |edge: f64, x: f64| -> f64 { if x >= edge { 1.0 } else { 0.0 } });

    // ── Pseudo-random ────────────────────────────────────────────────────────
    engine.register_fn("random_float", |seed: i64| -> f64 {
        let h = seed.wrapping_mul(0x517cc1b727220a95_i64)
            .wrapping_add(0x6c62272e07bb0142_i64);
        ((h & 0x7FFF_FFFF) as f64) / (0x7FFF_FFFF_u64 as f64)
    });
    engine.register_fn("random_int", |seed: i64, lo: i64, hi: i64| -> i64 {
        let h = seed.wrapping_mul(0x517cc1b727220a95_i64).wrapping_add(0x6c62272e07bb0142_i64);
        let r = ((h & 0x7FFF_FFFF) as f64) / (0x7FFF_FFFF_u64 as f64);
        lo + (r * (hi - lo) as f64) as i64
    });

    // ── Noise ────────────────────────────────────────────────────────────────
    engine.register_fn("noise_1d", |x: f64| -> f64 {
        // Value noise via integer hash
        let ix = x.floor() as i64;
        let fx = x.fract();
        let smooth = fx * fx * (3.0 - 2.0 * fx);
        let h0 = ((ix.wrapping_mul(0x517cc1b727220a95_i64)) & 0xFFFF) as f64 / 65535.0;
        let h1 = (((ix + 1).wrapping_mul(0x517cc1b727220a95_i64)) & 0xFFFF) as f64 / 65535.0;
        h0 * (1.0 - smooth) + h1 * smooth
    });

    engine.register_fn("noise_2d", |x: f64, y: f64| -> f64 {
        let ix = x.floor() as i64;
        let iy = y.floor() as i64;
        let fx = x.fract();
        let fy = y.fract();
        let ux = fx * fx * (3.0 - 2.0 * fx);
        let uy = fy * fy * (3.0 - 2.0 * fy);
        let hash = |px: i64, py: i64| -> f64 {
            let h = px.wrapping_mul(1619_i64)
                .wrapping_add(py.wrapping_mul(31337_i64))
                .wrapping_mul(0x517cc1b727220a95_i64);
            ((h & 0xFFFF) as f64) / 65535.0
        };
        let n00 = hash(ix, iy);
        let n10 = hash(ix + 1, iy);
        let n01 = hash(ix, iy + 1);
        let n11 = hash(ix + 1, iy + 1);
        (n00 * (1.0 - ux) + n10 * ux) * (1.0 - uy) + (n01 * (1.0 - ux) + n11 * ux) * uy
    });

    engine.register_fn("noise_3d", |x: f64, y: f64, z: f64| -> f64 {
        let ix = x.floor() as i64;
        let iy = y.floor() as i64;
        let iz = z.floor() as i64;
        let hash = |px: i64, py: i64, pz: i64| -> f64 {
            let h = px.wrapping_mul(1619_i64)
                .wrapping_add(py.wrapping_mul(31337_i64))
                .wrapping_add(pz.wrapping_mul(6971_i64))
                .wrapping_mul(0x517cc1b727220a95_i64);
            ((h & 0xFFFF) as f64) / 65535.0
        };
        // Trilinear blend
        let fx = x.fract(); let fy = y.fract(); let fz = z.fract();
        let ux = fx * fx * (3.0 - 2.0 * fx);
        let uy = fy * fy * (3.0 - 2.0 * fy);
        let uz = fz * fz * (3.0 - 2.0 * fz);
        let lerp_f = |a: f64, b: f64, t: f64| a + t * (b - a);
        let n000 = hash(ix, iy, iz);       let n100 = hash(ix+1, iy, iz);
        let n010 = hash(ix, iy+1, iz);     let n110 = hash(ix+1, iy+1, iz);
        let n001 = hash(ix, iy, iz+1);     let n101 = hash(ix+1, iy, iz+1);
        let n011 = hash(ix, iy+1, iz+1);   let n111 = hash(ix+1, iy+1, iz+1);
        lerp_f(
            lerp_f(lerp_f(n000, n100, ux), lerp_f(n010, n110, ux), uy),
            lerp_f(lerp_f(n001, n101, ux), lerp_f(n011, n111, ux), uy),
            uz,
        )
    });

    // ── Vec3 extended math ───────────────────────────────────────────────────
    engine.register_fn("dot", |a: core_math::Vec3, b: core_math::Vec3| -> f64 { a.dot(b) as f64 });
    engine.register_fn("cross", |a: core_math::Vec3, b: core_math::Vec3| -> core_math::Vec3 { a.cross(b) });
    engine.register_fn("length", |v: &mut core_math::Vec3| -> f64 { v.length() as f64 });
    engine.register_fn("normalize", |v: &mut core_math::Vec3| -> core_math::Vec3 { v.normalize_or_zero() });
    engine.register_fn("distance", |a: core_math::Vec3, b: core_math::Vec3| -> f64 { (b - a).length() as f64 });
    engine.register_fn("lerp_vec3", |a: core_math::Vec3, b: core_math::Vec3, t: f64| -> core_math::Vec3 {
        a + (b - a) * t as f32
    });
}
