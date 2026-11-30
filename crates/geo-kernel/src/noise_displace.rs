//! Procedural Noise Displacement (v2.7.0).
//!
//! Applies LCG/value-noise-based vertex displacement along mesh normals for
//! organic rock, skin, and terrain detailing. Supports whole-mesh and
//! brush-area application with fractal Brownian motion (fBm) layering.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use crate::sculpt::BrushFalloff;

/// Type of procedural noise to generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoiseType {
    /// Smooth value noise with trilinear interpolation.
    #[default]
    Value,
    /// Turbulence (abs of value noise) for sharp ridges.
    Turbulence,
    /// Stepped/cellular effect for skin pore / stone feel.
    Cellular,
}

/// Parameters controlling a noise displacement pass.
#[derive(Debug, Clone)]
pub struct NoiseDisplaceSettings {
    pub noise_type: NoiseType,
    /// World-space frequency (larger = finer detail).
    pub scale: f32,
    /// Maximum displacement distance along vertex normal.
    pub strength: f32,
    /// fBm octave count (1 = single layer, up to 8).
    pub octaves: u32,
    /// Per-octave amplitude decay (0.0–1.0; 0.5 is classic).
    pub roughness: f32,
    /// Seed offset applied to noise coordinates.
    pub seed: u32,
}

impl Default for NoiseDisplaceSettings {
    fn default() -> Self {
        Self {
            noise_type: NoiseType::Value,
            scale: 2.0,
            strength: 0.15,
            octaves: 4,
            roughness: 0.5,
            seed: 0,
        }
    }
}

// ─── Internal noise primitives ───────────────────────────────────────────────

fn lcg_hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let s = seed as i32;
    let mut h = x.wrapping_mul(1619)
        .wrapping_add(y.wrapping_mul(31337))
        .wrapping_add(z.wrapping_mul(6971))
        .wrapping_add(s.wrapping_mul(1013));
    h ^= h >> 13;
    h = h.wrapping_mul(h.wrapping_mul(h).wrapping_add(0x6c62272eu32 as i32));
    h ^= h >> 11;
    (h & 0x7fff_ffff) as f32 / 0x7fff_ffff_u32 as f32
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let iz = z.floor() as i32;
    let ux = smoothstep(x - ix as f32);
    let uy = smoothstep(y - iy as f32);
    let uz = smoothstep(z - iz as f32);

    let v = |dx, dy, dz| lcg_hash(ix + dx, iy + dy, iz + dz, seed);
    let x00 = v(0,0,0) + ux * (v(1,0,0) - v(0,0,0));
    let x10 = v(0,1,0) + ux * (v(1,1,0) - v(0,1,0));
    let x01 = v(0,0,1) + ux * (v(1,0,1) - v(0,0,1));
    let x11 = v(0,1,1) + ux * (v(1,1,1) - v(0,1,1));
    let y0 = x00 + uy * (x10 - x00);
    let y1 = x01 + uy * (x11 - x01);
    y0 + uz * (y1 - y0)
}

fn fbm(x: f32, y: f32, z: f32, settings: &NoiseDisplaceSettings) -> f32 {
    let octaves = settings.octaves.min(8);
    let mut value = 0.0_f32;
    let mut amp = 1.0_f32;
    let mut freq = 1.0_f32;
    let mut max_amp = 0.0_f32;
    for oct in 0..octaves {
        let nx = x * freq;
        let ny = y * freq;
        let nz = z * freq;
        let seed = settings.seed.wrapping_add(oct * 1973);
        let raw = value_noise(nx, ny, nz, seed);
        let shaped = match settings.noise_type {
            NoiseType::Value => raw,
            NoiseType::Turbulence => (raw * 2.0 - 1.0).abs(),
            NoiseType::Cellular => {
                // Approximate cellular: distance to nearest cell corner
                let cx = (nx + 0.5).floor();
                let cy = (ny + 0.5).floor();
                let cz = (nz + 0.5).floor();
                let d = Vec3::new(nx - cx, ny - cy, nz - cz).length();
                (1.0 - d * 2.0).clamp(0.0, 1.0)
            }
        };
        value += shaped * amp;
        max_amp += amp;
        amp *= settings.roughness;
        freq *= 2.0;
    }
    value / max_amp.max(1e-6)
}

// ─── Mesh extension methods ───────────────────────────────────────────────────

impl Mesh {
    /// Displaces all vertices along their normals by procedural noise.
    pub fn apply_noise_displacement(&mut self, settings: &NoiseDisplaceSettings) {
        let scale = settings.scale.max(1e-4);
        let str = settings.strength;

        let pairs: Vec<(VertexKey, Vec3, Vec3)> = self
            .vertices
            .iter()
            .map(|(vk, v)| (vk, v.position, v.normal))
            .collect();

        for (vk, pos, normal) in pairs {
            let n = fbm(pos.x * scale, pos.y * scale, pos.z * scale, settings);
            // Remap noise [0,1] → [-0.5, 0.5] for symmetric displacement
            let disp = (n - 0.5) * 2.0 * str;
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += normal * disp;
            }
        }

        self.update_normals();
    }

    /// Applies noise displacement within `radius` of `hit_point`, masked by
    /// `sculpt_mask` and weighted by `falloff`.
    pub fn apply_noise_brush(
        &mut self,
        hit_point: Vec3,
        radius: f32,
        strength_scale: f32,
        falloff: BrushFalloff,
        settings: &NoiseDisplaceSettings,
    ) -> usize {
        let r = radius.max(1e-4);
        let scale = settings.scale.max(1e-4);

        let pairs: Vec<(VertexKey, Vec3, Vec3, f32)> = self
            .vertices
            .iter()
            .filter_map(|(vk, v)| {
                let dist = (v.position - hit_point).length();
                if dist > r {
                    return None;
                }
                let t = dist / r;
                let m = 1.0 - t;
                let w = match falloff {
                    BrushFalloff::Smooth => m * m * (3.0 - 2.0 * m),
                    BrushFalloff::Linear => m,
                    BrushFalloff::Sharp => m * m * m,
                    BrushFalloff::Spherical => (1.0 - t * t).max(0.0).sqrt(),
                };
                let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                Some((vk, v.position, v.normal, w * unmasked))
            })
            .collect();

        let count = pairs.len();
        for (vk, pos, normal, w) in pairs {
            let n = fbm(pos.x * scale, pos.y * scale, pos.z * scale, settings);
            let disp = (n - 0.5) * 2.0 * settings.strength * strength_scale * w;
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += normal * disp;
            }
        }

        if count > 0 {
            self.update_normals();
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_noise_displacement_moves_vertices() {
        let original = Primitives::create_cube(2.0);
        let mut mesh = original.clone();
        let settings = NoiseDisplaceSettings { strength: 0.5, ..Default::default() };
        mesh.apply_noise_displacement(&settings);
        let moved = mesh
            .vertices
            .keys()
            .any(|vk| (mesh.vertices[vk].position - original.vertices[vk].position).length() > 1e-4);
        assert!(moved);
    }

    #[test]
    fn test_noise_brush_affects_nearby_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 16, 16);
        let settings = NoiseDisplaceSettings::default();
        let affected = mesh.apply_noise_brush(Vec3::Y, 0.5, 1.0, BrushFalloff::Smooth, &settings);
        assert!(affected > 0);
    }

    #[test]
    fn test_all_noise_types_compile() {
        let mut mesh = Primitives::create_cube(1.0);
        for nt in [NoiseType::Value, NoiseType::Turbulence, NoiseType::Cellular] {
            let settings = NoiseDisplaceSettings { noise_type: nt, ..Default::default() };
            mesh.apply_noise_displacement(&settings);
        }
    }
}
