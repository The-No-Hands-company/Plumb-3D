use crate::cage_deform::CageBinding;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;

/// Non-destructive Gerstner-wave ocean surface displacement modifier.
#[derive(Debug, Clone)]
pub struct OceanModifier {
    pub time: f32,
    pub wind_speed: f32,
    pub wave_scale: f32,
    pub choppiness: f32,
    pub seed: u32,
    pub enabled: bool,
}

impl Default for OceanModifier {
    fn default() -> Self {
        Self {
            time: 0.0,
            wind_speed: 6.0,
            wave_scale: 0.35,
            choppiness: 0.45,
            seed: 42,
            enabled: true,
        }
    }
}

impl OceanModifier {
    #[must_use]
    pub fn new(time: f32, wind_speed: f32, wave_scale: f32, choppiness: f32) -> Self {
        Self {
            time,
            wind_speed,
            wave_scale,
            choppiness,
            seed: 42,
            enabled: true,
        }
    }
}

impl Modifier for OceanModifier {
    fn name(&self) -> &str {
        "Ocean"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        if !self.enabled {
            return Ok(out);
        }
        let scale = if self.wave_scale.is_finite() {
            self.wave_scale.max(0.0)
        } else {
            0.35
        };
        if scale <= 0.0 {
            return Ok(out);
        }
        let chop = if self.choppiness.is_finite() {
            self.choppiness.clamp(0.0, 1.5)
        } else {
            0.45
        };
        let t = if self.time.is_finite() { self.time } else { 0.0 };
        let speed = if self.wind_speed.is_finite() {
            self.wind_speed.max(0.1)
        } else {
            6.0
        };

        // 4 directional Gerstner wave octaves seeded deterministically
        let base_angle = (self.seed as f32) * 0.618_034;
        let waves = [
            (base_angle + 0.15, 0.85_f32, 1.0_f32),
            (base_angle + 0.85, 1.45_f32, 0.55_f32),
            (base_angle - 0.55, 2.30_f32, 0.30_f32),
            (base_angle + 1.40, 3.80_f32, 0.15_f32),
        ];

        for v in out.vertices.values_mut() {
            let p = v.position;
            let mut disp = Vec3::ZERO;
            for (dir_ang, freq, amp_w) in waves {
                let dir = core_math::Vec2::new(dir_ang.cos(), dir_ang.sin()).normalize();
                let amp = scale * amp_w;
                let phase = freq * (dir.x * p.x + dir.y * p.z) - (speed * freq).sqrt() * t;
                let (s, c) = phase.sin_cos();
                disp.x += chop * amp * dir.x * c;
                disp.z += chop * amp * dir.y * c;
                disp.y += amp * s;
            }
            v.position += disp;
        }
        out.update_normals();
        Ok(out)
    }
}

/// Non-destructive Surface Deform modifier binding a target mesh to a rest/deformed surface mesh.
#[derive(Debug, Clone)]
pub struct SurfaceDeformModifier {
    pub rest_surface: Mesh,
    pub deformed_surface: Mesh,
    pub strength: f32,
    pub enabled: bool,
}

impl SurfaceDeformModifier {
    #[must_use]
    pub fn new(rest_surface: Mesh, deformed_surface: Mesh, strength: f32) -> Self {
        Self {
            rest_surface,
            deformed_surface,
            strength: strength.clamp(0.0, 1.0),
            enabled: true,
        }
    }
}

impl Modifier for SurfaceDeformModifier {
    fn name(&self) -> &str {
        "Surface Deform"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        if !self.enabled || self.rest_surface.faces.is_empty() || self.deformed_surface.faces.is_empty() {
            return Ok(out);
        }
        let mut binding = CageBinding::bind(&out, &self.rest_surface);
        binding.strength = if self.strength.is_finite() {
            self.strength.clamp(0.0, 1.0)
        } else {
            1.0
        };
        binding.apply(&mut out, &self.deformed_surface);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_ocean_modifier_when_applied_to_plane_should_displace_heights() {
        let plane = Primitives::create_plane(8.0, 8.0, 8, 8);
        let ocean = OceanModifier::new(1.5, 6.0, 0.5, 0.4);
        let out = ocean.apply(&plane).expect("ocean apply");
        let max_y = out
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = out
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::INFINITY, f32::min);
        assert!(max_y - min_y > 0.4);
    }

    #[test]
    fn test_surface_deform_when_surface_lifts_should_follow_surface() {
        let target = Primitives::create_plane(2.0, 2.0, 2, 2);
        let rest_surf = Primitives::create_plane(4.0, 4.0, 2, 2);
        let mut def_surf = rest_surf.clone();
        for v in def_surf.vertices.values_mut() {
            v.position.y += 3.0;
        }
        let mod_sd = SurfaceDeformModifier::new(rest_surf, def_surf, 1.0);
        let out = mod_sd.apply(&target).expect("surface deform apply");
        for v in out.vertices.values() {
            assert!((v.position.y - 3.0).abs() < 1e-3);
        }
    }
}
