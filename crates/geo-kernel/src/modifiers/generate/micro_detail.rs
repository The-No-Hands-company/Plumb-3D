//! Procedural Micro-Detail Displacement Modifier (v1.81.0).
//!
//! Operates directly on `SoaMesh` (`Arc<[Vec3]>`) with zero `SlotMap` overhead,
//! supporting FBM noise, ridged multifractal scars, cellular Voronoi, and hard-surface paneling.

use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Micro-detail procedural displacement pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MicroDetailPattern {
    FbmNoise,
    RidgedScars,
    CellularVoronoi,
    SciFiPanels,
}

/// Non-destructive micro-detail displacement modifier for high-density surfaces.
#[derive(Debug, Clone)]
pub struct MicroDetailModifier {
    pub name: String,
    pub pattern: MicroDetailPattern,
    pub frequency: f32,
    pub amplitude: f32,
    pub octaves: u32,
    pub enabled: bool,
}

impl MicroDetailModifier {
    #[must_use]
    pub fn new(pattern: MicroDetailPattern, frequency: f32, amplitude: f32, octaves: u32) -> Self {
        Self {
            name: "Micro-Detail Displace".to_string(),
            pattern,
            frequency: frequency.max(0.01),
            amplitude,
            octaves: octaves.clamp(1, 8),
            enabled: true,
        }
    }

    fn hash3(p: Vec3) -> f32 {
        let dot = p.x * 127.1 + p.y * 311.7 + p.z * 74.7;
        (dot.sin() * 43758.547).fract()
    }

    fn smooth_noise(p: Vec3) -> f32 {
        let i = Vec3::new(p.x.floor(), p.y.floor(), p.z.floor());
        let f = Vec3::new(p.x - i.x, p.y - i.y, p.z - i.z);
        let u = Vec3::new(
            f.x * f.x * (3.0 - 2.0 * f.x),
            f.y * f.y * (3.0 - 2.0 * f.y),
            f.z * f.z * (3.0 - 2.0 * f.z),
        );

        let n000 = Self::hash3(i);
        let n100 = Self::hash3(i + Vec3::new(1.0, 0.0, 0.0));
        let n010 = Self::hash3(i + Vec3::new(0.0, 1.0, 0.0));
        let n110 = Self::hash3(i + Vec3::new(1.0, 1.0, 0.0));
        let n001 = Self::hash3(i + Vec3::new(0.0, 0.0, 1.0));
        let n101 = Self::hash3(i + Vec3::new(1.0, 0.0, 1.0));
        let n011 = Self::hash3(i + Vec3::new(0.0, 1.0, 1.0));
        let n111 = Self::hash3(i + Vec3::new(1.0, 1.0, 1.0));

        let nx00 = n000 + (n100 - n000) * u.x;
        let nx10 = n010 + (n110 - n010) * u.x;
        let nx01 = n001 + (n101 - n001) * u.x;
        let nx11 = n011 + (n111 - n011) * u.x;
        let nxy0 = nx00 + (nx10 - nx00) * u.y;
        let nxy1 = nx01 + (nx11 - nx01) * u.y;
        (nxy0 + (nxy1 - nxy0) * u.z) * 2.0 - 1.0
    }

    /// Evaluates procedural displacement scalar in `[-1, 1]` at world/local `pos`.
    #[must_use]
    pub fn sample_displacement(&self, pos: Vec3) -> f32 {
        let mut amp = 1.0_f32;
        let mut freq = self.frequency;
        let mut sum = 0.0_f32;
        let mut norm = 0.0_f32;

        match self.pattern {
            MicroDetailPattern::FbmNoise => {
                for _ in 0..self.octaves {
                    sum += Self::smooth_noise(pos * freq) * amp;
                    norm += amp;
                    freq *= 2.05;
                    amp *= 0.5;
                }
                (sum / norm.max(1e-5)) * self.amplitude
            }
            MicroDetailPattern::RidgedScars => {
                for _ in 0..self.octaves {
                    let ridge = 1.0 - Self::smooth_noise(pos * freq).abs();
                    sum += ridge * ridge * amp;
                    norm += amp;
                    freq *= 2.15;
                    amp *= 0.5;
                }
                ((sum / norm.max(1e-5)) * 2.0 - 1.0) * self.amplitude
            }
            MicroDetailPattern::CellularVoronoi => {
                let sp = pos * freq;
                let cell = Vec3::new(sp.x.floor(), sp.y.floor(), sp.z.floor());
                let mut min_d = 10.0_f32;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            let c = cell + Vec3::new(dx as f32, dy as f32, dz as f32);
                            let jitter = Vec3::new(
                                Self::hash3(c),
                                Self::hash3(c + Vec3::splat(17.3)),
                                Self::hash3(c + Vec3::splat(41.7)),
                            );
                            let d = (sp - (c + jitter)).length();
                            min_d = min_d.min(d);
                        }
                    }
                }
                (1.0 - min_d.clamp(0.0, 1.0) * 1.4) * self.amplitude
            }
            MicroDetailPattern::SciFiPanels => {
                let sp = pos * freq;
                let gx = (sp.x.fract() - 0.5).abs();
                let gy = (sp.y.fract() - 0.5).abs();
                let gz = (sp.z.fract() - 0.5).abs();
                let seam = (0.48 - gx.max(gy.max(gz))).clamp(0.0, 0.04) / 0.04;
                let plate = Self::hash3(Vec3::new(sp.x.floor(), sp.y.floor(), sp.z.floor()));
                (seam * (0.4 + 0.6 * plate) - 0.25) * self.amplitude
            }
        }
    }
}

impl Default for MicroDetailModifier {
    fn default() -> Self {
        Self::new(MicroDetailPattern::FbmNoise, 6.0, 0.03, 4)
    }
}

impl Modifier for MicroDetailModifier {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        for v in out.vertices.values_mut() {
            let d = self.sample_displacement(v.position);
            v.position += v.normal * d;
        }
        out.update_normals();
        Ok(out)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if let Some(soa) = input.as_soa() {
            let new_pos: Vec<Vec3> = if soa.positions.len() >= 2048 {
                use rayon::prelude::*;
                soa.positions
                    .par_iter()
                    .enumerate()
                    .map(|(i, &p)| {
                        let norm = soa.normals.get(i).copied().unwrap_or(Vec3::Y);
                        p + norm * self.sample_displacement(p)
                    })
                    .collect()
            } else {
                soa.positions
                    .iter()
                    .enumerate()
                    .map(|(i, &p)| {
                        let norm = soa.normals.get(i).copied().unwrap_or(Vec3::Y);
                        p + norm * self.sample_displacement(p)
                    })
                    .collect()
            };
            return Ok(GeometryPayload::from_soa(
                soa.with_deformed_positions(new_pos),
            ));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry_payload::SoaMesh;
    use crate::primitives::Primitives;
    use std::sync::Arc;

    #[test]
    fn test_micro_detail_displaces_soa_without_losing_index_sharing() {
        let sphere = Primitives::create_uv_sphere(1.0, 16, 12);
        let base_soa = Arc::new(SoaMesh::from_half_edge(&sphere));
        let base = GeometryPayload::Soa(Arc::clone(&base_soa));

        let mod_fbm = MicroDetailModifier::new(MicroDetailPattern::RidgedScars, 5.0, 0.05, 3);
        let out = mod_fbm.evaluate_payload(&base).expect("micro detail eval");
        let out_soa = out.as_soa().expect("remains SoA");
        assert!(Arc::ptr_eq(&base_soa.indices, &out_soa.indices));
        assert!(!Arc::ptr_eq(&base_soa.positions, &out_soa.positions));
    }
}
