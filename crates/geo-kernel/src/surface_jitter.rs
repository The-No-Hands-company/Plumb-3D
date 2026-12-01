//! Deterministic Organic Surface Jitter & Micro-Detail (v2.35.0).
//!
//! Displaces unmasked vertices along their surface normals using a deterministic
//! multi-frequency trigonometric spatial field for instant stone/skin/roughness breakup.

use core_math::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct SurfaceJitterSettings {
    pub amplitude: f32,
    pub frequency: f32,
    pub seed: u32,
}

impl Default for SurfaceJitterSettings {
    fn default() -> Self {
        Self {
            amplitude: 0.04,
            frequency: 6.0,
            seed: 42,
        }
    }
}

fn eval_field(p: Vec3, freq: f32, seed: u32) -> f32 {
    let s = seed as f32 * 1.37;
    let q = p * freq + Vec3::splat(s);
    let a = q.x.sin() * q.y.cos() + (q.y * 1.3 + q.z).sin();
    let b = (q.z * 1.7 - q.x * 0.9).cos() * 0.5;
    (a + b) / 1.5
}

impl Mesh {
    /// Applies deterministic multi-frequency normal jitter to all unmasked vertices.
    /// Returns the number of displaced vertices.
    pub fn apply_surface_jitter(&mut self, settings: &SurfaceJitterSettings) -> usize {
        self.update_normals();
        if self.vertices.is_empty() || settings.amplitude.abs() < 1e-7 {
            return 0;
        }

        let mut displaced = 0usize;
        for (_, v) in &mut self.vertices {
            let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if unmasked < 1e-4 {
                continue;
            }
            let n = v.normal.normalize_or_zero();
            if n.length_squared() < 1e-6 {
                continue;
            }
            let delta = eval_field(v.position, settings.frequency, settings.seed)
                * settings.amplitude
                * unmasked;
            if delta.abs() > 1e-7 {
                v.position += n * delta;
                displaced += 1;
            }
        }

        if displaced > 0 {
            self.update_normals();
        }
        displaced
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_surface_jitter_respects_mask() {
        let mut sphere = Primitives::create_uv_sphere(1.0, 12, 8);
        let moved = sphere.apply_surface_jitter(&SurfaceJitterSettings::default());
        assert!(moved > 0);

        for (_, v) in &mut sphere.vertices {
            v.sculpt_mask = 1.0;
        }
        let masked_moved = sphere.apply_surface_jitter(&SurfaceJitterSettings::default());
        assert_eq!(masked_moved, 0);
    }
}
