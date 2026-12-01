//! Procedural Noise Maker (v2.19.0).
//!
//! A ZBrush-style displacement noise stack: apply stacked procedural noise
//! patterns as normal-axis displacement on the mesh surface. Five noise types
//! cover the most common sculpting needs without any external library.
//!
//! All noise is deterministic (seed-based LCG + value interpolation) and
//! respects `sculpt_mask` as a resistance factor.
//!
//! # Usage
//! ```ignore
//! let settings = NoiseMakerSettings {
//!     noise_type: NoiseMakerType::Fractal,
//!     scale: 4.0,
//!     strength: 0.05,
//!     octaves: 4,
//!     roughness: 0.5,
//!     seed: 0,
//! };
//! mesh.apply_noise_maker(&settings);
//! ```

use core_math::Vec3;

use crate::mesh::Mesh;

// ─── Noise type ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoiseMakerType {
    /// Smooth value noise — gentle organic undulation.
    Cellular,
    /// fBm (fractal Brownian motion) — layered detail.
    Fractal,
    /// Domain-distorted noise — turbulent, twisted flow.
    Distorted,
    /// Marble-vein pattern — alternating bands.
    Marble,
    /// Soft cloud puffs (abs of fractal noise).
    Cloud,
}

// ─── Settings ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct NoiseMakerSettings {
    pub noise_type: NoiseMakerType,
    /// World-space frequency of the base noise pattern.
    pub scale: f32,
    /// Peak displacement along vertex normal (world units).
    pub strength: f32,
    /// Number of octave layers (1–8, clamped internally).
    pub octaves: u32,
    /// Persistence per octave (0 = smooth, 1 = fractal roughness).
    pub roughness: f32,
    /// Deterministic random seed.
    pub seed: u32,
}

impl Default for NoiseMakerSettings {
    fn default() -> Self {
        Self {
            noise_type: NoiseMakerType::Fractal,
            scale: 3.0,
            strength: 0.04,
            octaves: 4,
            roughness: 0.5,
            seed: 42,
        }
    }
}

// ─── Internal value noise ────────────────────────────────────────────────────

fn hash3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut h = seed;
    h ^= (x as u32).wrapping_mul(2654435761);
    h ^= (y as u32).wrapping_mul(2246822519);
    h ^= (z as u32).wrapping_mul(3266489917);
    h = h.wrapping_mul(668265263);
    h ^= h >> 15;
    ((h & 0x00FF_FFFF) as f32) / (0x00FF_FFFFu32 as f32)
}

fn smoothstep(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }

fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Trilinear-interpolated 3D value noise.
fn value_noise(p: Vec3, seed: u32) -> f32 {
    let ix = p.x.floor() as i32;
    let iy = p.y.floor() as i32;
    let iz = p.z.floor() as i32;
    let fx = smoothstep(p.x - p.x.floor());
    let fy = smoothstep(p.y - p.y.floor());
    let fz = smoothstep(p.z - p.z.floor());
    lerp(
        lerp(
            lerp(hash3(ix,   iy,   iz,   seed), hash3(ix+1, iy,   iz,   seed), fx),
            lerp(hash3(ix,   iy+1, iz,   seed), hash3(ix+1, iy+1, iz,   seed), fx),
            fy,
        ),
        lerp(
            lerp(hash3(ix,   iy,   iz+1, seed), hash3(ix+1, iy,   iz+1, seed), fx),
            lerp(hash3(ix,   iy+1, iz+1, seed), hash3(ix+1, iy+1, iz+1, seed), fx),
            fy,
        ),
        fz,
    )
}

fn fbm(p: Vec3, octaves: u32, roughness: f32, seed: u32) -> f32 {
    let count = octaves.clamp(1, 8);
    let mut value = 0.0_f32;
    let mut amp = 1.0_f32;
    let mut freq = 1.0_f32;
    let mut max_amp = 0.0_f32;
    for i in 0..count {
        value += value_noise(p * freq, seed.wrapping_add(i * 7919)) * amp;
        max_amp += amp;
        amp *= roughness;
        freq *= 2.0;
    }
    value / max_amp
}

fn sample_noise(p: Vec3, settings: &NoiseMakerSettings) -> f32 {
    let sp = p * settings.scale;
    let seed = settings.seed;
    match settings.noise_type {
        NoiseMakerType::Cellular => value_noise(sp, seed),
        NoiseMakerType::Fractal  => fbm(sp, settings.octaves, settings.roughness, seed),
        NoiseMakerType::Distorted => {
            let dx = fbm(sp + Vec3::new(1.7, 9.2, 3.1), 2, settings.roughness, seed);
            let dy = fbm(sp + Vec3::new(8.3, 2.8, 5.6), 2, settings.roughness, seed);
            let dz = fbm(sp + Vec3::new(4.1, 7.3, 1.2), 2, settings.roughness, seed);
            fbm(sp + Vec3::new(dx, dy, dz), settings.octaves, settings.roughness, seed)
        }
        NoiseMakerType::Marble => {
            let raw = fbm(sp, settings.octaves, settings.roughness, seed);
            (std::f32::consts::PI * 4.0 * (sp.x + raw)).sin() * 0.5 + 0.5
        }
        NoiseMakerType::Cloud => {
            let raw = fbm(sp, settings.octaves, settings.roughness, seed);
            (raw * 2.0 - 1.0).abs()
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Displace each vertex along its normal by a procedural noise value.
    /// `sculpt_mask` resists displacement (mask = 1.0 → no displacement).
    pub fn apply_noise_maker(&mut self, settings: &NoiseMakerSettings) {
        let keys: Vec<_> = self.vertices.keys().collect();
        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let n_val = sample_noise(v.position, settings);
            // Map [0,1] → [-0.5, 0.5] for centred displacement.
            let disp = (n_val - 0.5) * 2.0 * settings.strength * (1.0 - v.sculpt_mask);
            let pos  = v.position + v.normal * disp;
            if let Some(v) = self.vertices.get_mut(vk) { v.position = pos; }
        }
        self.update_normals();
    }

    /// Apply noise only within `radius` of `center` with a cosine falloff.
    pub fn apply_noise_maker_region(
        &mut self,
        settings: &NoiseMakerSettings,
        center: Vec3,
        radius: f32,
    ) {
        let r2 = radius * radius;
        let keys: Vec<_> = self.vertices.keys().collect();
        for vk in keys {
            let Some(v) = self.vertices.get(vk) else { continue };
            let d2 = (v.position - center).length_squared();
            if d2 > r2 { continue; }
            let falloff = {
                let t = (d2 / r2).sqrt();
                (std::f32::consts::FRAC_PI_2 * t).cos()
            };
            let n_val = sample_noise(v.position, settings);
            let disp = (n_val - 0.5) * 2.0 * settings.strength * falloff * (1.0 - v.sculpt_mask);
            let pos  = v.position + v.normal * disp;
            if let Some(v) = self.vertices.get_mut(vk) { v.position = pos; }
        }
        self.update_normals();
    }

    /// Layer multiple noise bands: each `NoiseMakerSettings` in `stack` is
    /// applied in order, accumulating the displacement.
    pub fn apply_noise_stack(&mut self, stack: &[NoiseMakerSettings]) {
        for s in stack { self.apply_noise_maker(s); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_noise_maker_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.apply_noise_maker(&NoiseMakerSettings::default());
        let any_moved = mesh.vertices.values()
            .zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-5);
        assert!(any_moved, "noise maker should displace at least some vertices");
    }

    #[test]
    fn test_noise_maker_respects_full_mask() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        for v in mesh.vertices.values_mut() { v.sculpt_mask = 1.0; }
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        mesh.apply_noise_maker(&NoiseMakerSettings::default());
        let any_moved = mesh.vertices.values()
            .zip(orig.iter())
            .any(|(v, &o)| (v.position - o).length() > 1e-5);
        assert!(!any_moved, "fully masked mesh must not be displaced");
    }

    #[test]
    fn test_noise_types_produce_distinct_results() {
        let orig_mesh = {
            let mut m = Primitives::create_uv_sphere(1.0, 6, 6);
            m.update_normals();
            m
        };
        let positions_for = |nt: NoiseMakerType| {
            let mut m = orig_mesh.clone();
            m.apply_noise_maker(&NoiseMakerSettings {
                noise_type: nt, strength: 0.1, ..Default::default()
            });
            m.vertices.values().map(|v| v.position).collect::<Vec<_>>()
        };
        let fractal  = positions_for(NoiseMakerType::Fractal);
        let marble   = positions_for(NoiseMakerType::Marble);
        let distinct = fractal.iter().zip(marble.iter())
            .any(|(a, b)| (a - b).length() > 1e-5);
        assert!(distinct, "different noise types must produce different displacements");
    }

    #[test]
    fn test_noise_maker_region_limited() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig: Vec<_> = mesh.vertices.values().map(|v| v.position).collect();
        // Apply to a tiny region far from most sphere vertices.
        mesh.apply_noise_maker_region(
            &NoiseMakerSettings { strength: 1.0, ..Default::default() },
            Vec3::new(0.0, 10.0, 0.0),
            0.1,
        );
        // Most vertices should be unchanged.
        let unchanged = mesh.vertices.values()
            .zip(orig.iter())
            .filter(|(v, &o)| (v.position - o).length() < 1e-4)
            .count();
        assert!(unchanged > mesh.vertices.len() / 2, "region noise should leave most vertices untouched");
    }
}
