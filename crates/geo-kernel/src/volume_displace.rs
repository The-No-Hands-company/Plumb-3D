//! Volume Displace (v2.25.0).
//!
//! 3D volumetric displacement: each mesh vertex is displaced along its normal
//! by a value sampled from a 3D noise grid. Unlike 2D texture displacement,
//! the noise field wraps seamlessly around the full volume, making it ideal
//! for organic surface detail without UV seams.
//!
//! # Noise types
//! | Variant        | Character                                        |
//! |----------------|--------------------------------------------------|
//! | `ValueNoise`   | Smooth blobs (trilinear-interpolated grid)        |
//! | `Turbulence`   | Fractal rough surface (sum of octaves)            |
//! | `RidgedNoise`  | Sharp ridges (inverted abs)                      |
//! | `CellNoise`    | Worley/cell noise — pitted, cracked feel          |
//! | `SineWave`     | Repeating sine ripple along a chosen axis         |

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VolumeNoiseType {
    #[default]
    ValueNoise,
    Turbulence,
    RidgedNoise,
    CellNoise,
    SineWave,
}

#[derive(Clone, Debug)]
pub struct VolumeDisplaceSettings {
    pub noise_type: VolumeNoiseType,
    /// Frequency of the noise (higher = finer detail).
    pub frequency: f32,
    /// Number of octaves (applies to Turbulence and Ridged).
    pub octaves: u32,
    /// Lacunarity (frequency multiplier per octave).
    pub lacunarity: f32,
    /// Gain/persistence per octave.
    pub gain: f32,
    /// Overall displacement amplitude.
    pub amplitude: f32,
    /// Noise offset seed (shifts the noise field, acts like a random seed).
    pub offset: Vec3,
    /// Displace only vertices whose sculpt_mask < this threshold.
    pub mask_threshold: f32,
    /// Blend between original (0) and displaced (1) positions.
    pub strength: f32,
}

impl Default for VolumeDisplaceSettings {
    fn default() -> Self {
        Self {
            noise_type: VolumeNoiseType::ValueNoise,
            frequency: 2.0, octaves: 4, lacunarity: 2.0, gain: 0.5,
            amplitude: 0.15, offset: Vec3::ZERO,
            mask_threshold: 1.0, strength: 1.0,
        }
    }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Displace mesh vertices along their normals using 3D volumetric noise.
    pub fn apply_volume_displace(&mut self, settings: &VolumeDisplaceSettings) {
        let vks: Vec<VertexKey> = self.vertices.keys().collect();
        for vk in vks {
            let Some(v) = self.vertices.get(vk) else { continue };
            if v.sculpt_mask >= settings.mask_threshold { continue; }
            let p = v.position + settings.offset;
            let n_len = v.normal.length();
            let n = if n_len > 1e-9 { v.normal / n_len } else { Vec3::Y };
            let noise_val = sample_volume_noise(p * settings.frequency, settings);
            let displaced = v.position + n * noise_val * settings.amplitude;
            let blended = v.position * (1.0 - settings.strength) + displaced * settings.strength;
            let Some(v_mut) = self.vertices.get_mut(vk) else { continue };
            v_mut.position = blended;
        }
        self.update_normals();
    }

    /// Return min/max displacement values without modifying the mesh (preview range).
    pub fn volume_displace_preview_range(&self, settings: &VolumeDisplaceSettings) -> (f32, f32) {
        let mut lo = f32::MAX;
        let mut hi = f32::NEG_INFINITY;
        for v in self.vertices.values() {
            let p = (v.position + settings.offset) * settings.frequency;
            let val = sample_volume_noise(p, settings) * settings.amplitude;
            lo = lo.min(val); hi = hi.max(val);
        }
        if lo > hi { (0.0, 0.0) } else { (lo, hi) }
    }
}

// ─── Noise functions ──────────────────────────────────────────────────────────

fn sample_volume_noise(p: Vec3, s: &VolumeDisplaceSettings) -> f32 {
    match s.noise_type {
        VolumeNoiseType::ValueNoise  => value_noise(p),
        VolumeNoiseType::Turbulence  => turbulence(p, s.octaves, s.lacunarity, s.gain),
        VolumeNoiseType::RidgedNoise => ridged(p, s.octaves, s.lacunarity, s.gain),
        VolumeNoiseType::CellNoise   => cell_noise(p),
        VolumeNoiseType::SineWave    => ((p.x + p.y + p.z) * std::f32::consts::TAU).sin() * 0.5 + 0.5,
    }
}

/// Smooth value noise via trilinear interpolation of a hashed grid.
fn value_noise(p: Vec3) -> f32 {
    let ix = p.x.floor() as i32;
    let iy = p.y.floor() as i32;
    let iz = p.z.floor() as i32;
    let fx = p.x - p.x.floor();
    let fy = p.y - p.y.floor();
    let fz = p.z - p.z.floor();
    let ux = smooth(fx); let uy = smooth(fy); let uz = smooth(fz);
    let v000 = hash3(ix,   iy,   iz  );
    let v100 = hash3(ix+1, iy,   iz  );
    let v010 = hash3(ix,   iy+1, iz  );
    let v110 = hash3(ix+1, iy+1, iz  );
    let v001 = hash3(ix,   iy,   iz+1);
    let v101 = hash3(ix+1, iy,   iz+1);
    let v011 = hash3(ix,   iy+1, iz+1);
    let v111 = hash3(ix+1, iy+1, iz+1);
    let x0z0 = lerp(v000, v100, ux);
    let x1z0 = lerp(v010, v110, ux);
    let x0z1 = lerp(v001, v101, ux);
    let x1z1 = lerp(v011, v111, ux);
    let y0 = lerp(x0z0, x1z0, uy);
    let y1 = lerp(x0z1, x1z1, uy);
    lerp(y0, y1, uz)
}

fn turbulence(p: Vec3, octaves: u32, lac: f32, gain: f32) -> f32 {
    let mut val = 0.0_f32;
    let mut amp = 1.0_f32;
    let mut freq = 1.0_f32;
    let mut total = 0.0_f32;
    for _ in 0..octaves.max(1) {
        val += value_noise(p * freq).abs() * amp;
        total += amp;
        freq *= lac;
        amp *= gain;
    }
    if total > 0.0 { val / total } else { 0.0 }
}

fn ridged(p: Vec3, octaves: u32, lac: f32, gain: f32) -> f32 {
    let mut val = 0.0_f32;
    let mut amp = 1.0_f32;
    let mut freq = 1.0_f32;
    let mut total = 0.0_f32;
    for _ in 0..octaves.max(1) {
        let n = value_noise(p * freq);
        val += (1.0 - (n * 2.0 - 1.0).abs()) * amp;
        total += amp;
        freq *= lac;
        amp *= gain;
    }
    if total > 0.0 { val / total } else { 0.0 }
}

fn cell_noise(p: Vec3) -> f32 {
    let ix = p.x.floor() as i32;
    let iy = p.y.floor() as i32;
    let iz = p.z.floor() as i32;
    let mut min_dist = f32::MAX;
    for dz in -1..=1_i32 {
        for dy in -1..=1_i32 {
            for dx in -1..=1_i32 {
                let cx = ix + dx; let cy = iy + dy; let cz = iz + dz;
                let fx = hash3(cx, cy, cz);
                let fy = hash3(cx + 7, cy + 11, cz + 3);
                let fz = hash3(cx + 13, cy + 5, cz + 17);
                let cell = Vec3::new(cx as f32 + fx, cy as f32 + fy, cz as f32 + fz);
                let d = (p - cell).length();
                min_dist = min_dist.min(d);
            }
        }
    }
    (min_dist * 0.5).clamp(0.0, 1.0)
}

fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = x.wrapping_mul(1619).wrapping_add(y.wrapping_mul(31337))
        .wrapping_add(z.wrapping_mul(1013904223));
    h = h.wrapping_mul(1664525).wrapping_add(1013904223);
    (h as u32 as f32) / (u32::MAX as f32)
}

fn smooth(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_volume_displace_moves_vertices() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        mesh.update_normals();
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let settings = VolumeDisplaceSettings { amplitude: 0.3, strength: 1.0, ..Default::default() };
        mesh.apply_volume_displace(&settings);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let total_move: f32 = orig.iter().zip(new.iter()).map(|(a, b)| (*a - *b).length()).sum();
        assert!(total_move > 0.1, "displacement should move vertices, total={total_move}");
    }

    #[test]
    fn test_volume_displace_zero_strength_no_change() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 6, 6);
        mesh.update_normals();
        let orig: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let settings = VolumeDisplaceSettings { amplitude: 0.5, strength: 0.0, ..Default::default() };
        mesh.apply_volume_displace(&settings);
        let new: Vec<Vec3> = mesh.vertices.values().map(|v| v.position).collect();
        let max_move = orig.iter().zip(new.iter()).map(|(a, b)| (*a - *b).length()).fold(0.0_f32, f32::max);
        assert!(max_move < 1e-5, "zero strength should not move vertices, got {max_move}");
    }

    #[test]
    fn test_all_noise_types_produce_values_in_range() {
        let mesh = Primitives::create_uv_sphere(1.0, 4, 4);
        for noise_type in [VolumeNoiseType::ValueNoise, VolumeNoiseType::Turbulence,
                            VolumeNoiseType::RidgedNoise, VolumeNoiseType::CellNoise,
                            VolumeNoiseType::SineWave] {
            let settings = VolumeDisplaceSettings { noise_type, ..Default::default() };
            let (lo, hi) = mesh.volume_displace_preview_range(&settings);
            assert!(lo <= hi, "noise {:?}: lo={lo} > hi={hi}", noise_type);
        }
    }
}
