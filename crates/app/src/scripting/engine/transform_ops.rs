//! Transform and analysis bindings for the Rhai scripting engine.

use core_math::Vec3;
use geo_kernel::Mesh;
use rhai::Engine;

pub fn register(engine: &mut Engine) {
    // ── Transforms ───────────────────────────────────────────────────────────
    engine.register_fn("translate", |mesh: &mut Mesh, dx: f64, dy: f64, dz: f64| -> Mesh {
        let mut m = mesh.clone();
        let delta = Vec3::new(dx as f32, dy as f32, dz as f32);
        for (_, v) in m.vertices.iter_mut() {
            v.position += delta;
        }
        m.update_normals();
        m
    });

    engine.register_fn("scale_mesh", |mesh: &mut Mesh, sx: f64, sy: f64, sz: f64| -> Mesh {
        let mut m = mesh.clone();
        for (_, v) in m.vertices.iter_mut() {
            v.position.x *= sx as f32;
            v.position.y *= sy as f32;
            v.position.z *= sz as f32;
        }
        m.update_normals();
        m
    });

    engine.register_fn("scale_uniform", |mesh: &mut Mesh, s: f64| -> Mesh {
        let mut m = mesh.clone();
        for (_, v) in m.vertices.iter_mut() {
            v.position *= s as f32;
        }
        m.update_normals();
        m
    });

    engine.register_fn("rotate_x", |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut m = mesh.clone();
        let angle = (deg as f32).to_radians();
        let (sin, cos) = (angle.sin(), angle.cos());
        for (_, v) in m.vertices.iter_mut() {
            let y = v.position.y * cos - v.position.z * sin;
            let z = v.position.y * sin + v.position.z * cos;
            v.position.y = y;
            v.position.z = z;
        }
        m.update_normals();
        m
    });

    engine.register_fn("rotate_y", |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut m = mesh.clone();
        let angle = (deg as f32).to_radians();
        let (sin, cos) = (angle.sin(), angle.cos());
        for (_, v) in m.vertices.iter_mut() {
            let x = v.position.x * cos + v.position.z * sin;
            let z = -v.position.x * sin + v.position.z * cos;
            v.position.x = x;
            v.position.z = z;
        }
        m.update_normals();
        m
    });

    engine.register_fn("rotate_z", |mesh: &mut Mesh, deg: f64| -> Mesh {
        let mut m = mesh.clone();
        let angle = (deg as f32).to_radians();
        let (sin, cos) = (angle.sin(), angle.cos());
        for (_, v) in m.vertices.iter_mut() {
            let x = v.position.x * cos - v.position.y * sin;
            let y = v.position.x * sin + v.position.y * cos;
            v.position.x = x;
            v.position.y = y;
        }
        m.update_normals();
        m
    });

    engine.register_fn("mirror_x", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        for (_, v) in m.vertices.iter_mut() {
            v.position.x = -v.position.x;
        }
        m.update_normals();
        m
    });

    engine.register_fn("mirror_y", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        for (_, v) in m.vertices.iter_mut() {
            v.position.y = -v.position.y;
        }
        m.update_normals();
        m
    });

    engine.register_fn("mirror_z", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        for (_, v) in m.vertices.iter_mut() {
            v.position.z = -v.position.z;
        }
        m.update_normals();
        m
    });

    // ── Mesh Analysis ────────────────────────────────────────────────────────
    engine.register_fn("bounds_min", |mesh: &mut Mesh| -> Vec3 {
        let mut min = Vec3::splat(f32::MAX);
        for (_, v) in &mesh.vertices {
            min.x = min.x.min(v.position.x);
            min.y = min.y.min(v.position.y);
            min.z = min.z.min(v.position.z);
        }
        if mesh.vertices.is_empty() { Vec3::ZERO } else { min }
    });

    engine.register_fn("bounds_max", |mesh: &mut Mesh| -> Vec3 {
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for (_, v) in &mesh.vertices {
            max.x = max.x.max(v.position.x);
            max.y = max.y.max(v.position.y);
            max.z = max.z.max(v.position.z);
        }
        if mesh.vertices.is_empty() { Vec3::ZERO } else { max }
    });

    engine.register_fn("center", |mesh: &mut Mesh| -> Vec3 {
        if mesh.vertices.is_empty() { return Vec3::ZERO; }
        let sum: Vec3 = mesh.vertices.values().map(|v| v.position).fold(Vec3::ZERO, |a, b| a + b);
        sum / mesh.vertices.len() as f32
    });

    engine.register_fn("size", |mesh: &mut Mesh| -> Vec3 {
        if mesh.vertices.is_empty() { return Vec3::ZERO; }
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for (_, v) in &mesh.vertices {
            min.x = min.x.min(v.position.x); min.y = min.y.min(v.position.y); min.z = min.z.min(v.position.z);
            max.x = max.x.max(v.position.x); max.y = max.y.max(v.position.y); max.z = max.z.max(v.position.z);
        }
        max - min
    });

    engine.register_fn("compute_volume", |mesh: &mut Mesh| -> f64 {
        let mut vol = 0.0_f32;
        for (fk, _) in &mesh.faces {
            let verts = mesh.face_vertices(fk);
            if verts.len() >= 3 {
                let v0 = mesh.vertices[verts[0]].position;
                let v1 = mesh.vertices[verts[1]].position;
                let v2 = mesh.vertices[verts[2]].position;
                vol += v0.dot(v1.cross(v2)) / 6.0;
            }
        }
        vol.abs() as f64
    });

    engine.register_fn("compute_surface_area", |mesh: &mut Mesh| -> f64 {
        let mut area = 0.0_f32;
        for (fk, _) in &mesh.faces {
            let verts = mesh.face_vertices(fk);
            if verts.len() >= 3 {
                let v0 = mesh.vertices[verts[0]].position;
                let v1 = mesh.vertices[verts[1]].position;
                let v2 = mesh.vertices[verts[2]].position;
                area += 0.5 * (v1 - v0).cross(v2 - v0).length();
            }
        }
        area as f64
    });

    engine.register_fn("center_at_origin", |mesh: &mut Mesh| -> Mesh {
        let mut m = mesh.clone();
        if m.vertices.is_empty() { return m; }
        let sum: Vec3 = m.vertices.values().map(|v| v.position).fold(Vec3::ZERO, |a, b| a + b);
        let c = sum / m.vertices.len() as f32;
        for (_, v) in m.vertices.iter_mut() { v.position -= c; }
        m
    });

    engine.register_fn("normalize_size", |mesh: &mut Mesh, target: f64| -> Mesh {
        let mut m = mesh.clone();
        if m.vertices.is_empty() { return m; }
        let mut max_extent = 0.0_f32;
        for (_, v) in &m.vertices {
            let ext = v.position.length();
            if ext > max_extent { max_extent = ext; }
        }
        if max_extent > 1e-6 {
            let scale = target as f32 / max_extent;
            for (_, v) in m.vertices.iter_mut() { v.position *= scale; }
        }
        m.update_normals();
        m
    });
}
