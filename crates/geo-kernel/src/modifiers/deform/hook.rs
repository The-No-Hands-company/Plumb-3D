use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use rayon::prelude::*;
use std::sync::Arc;

/// Non-destructive Hook Deform Modifier (Blender Hook):
/// attracts/pulls vertices within `falloff_radius` toward `target_center` with smoothstep falloff.
#[derive(Debug, Clone)]
pub struct HookModifier {
    pub enabled: bool,
    pub target_center: Vec3,
    pub delta_offset: Vec3,
    pub falloff_radius: f32,
    pub strength: f32,
}

impl Default for HookModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            target_center: Vec3::ZERO,
            delta_offset: Vec3::new(0.0, 0.5, 0.0),
            falloff_radius: 1.5,
            strength: 1.0,
        }
    }
}

impl HookModifier {
    #[must_use]
    pub fn new(target_center: Vec3, delta_offset: Vec3, falloff_radius: f32, strength: f32) -> Self {
        Self {
            enabled: true,
            target_center,
            delta_offset,
            falloff_radius: falloff_radius.max(1e-4),
            strength: strength.clamp(0.0, 1.0),
        }
    }
}

fn hook_displace(
    pos: Vec3,
    center: Vec3,
    delta_offset: Vec3,
    radius: f32,
    strength: f32,
) -> Vec3 {
    let d = (pos - center).length();
    if d >= radius {
        return pos;
    }
    let t = 1.0 - (d / radius);
    let smooth = t * t * (3.0 - 2.0 * t);
    pos + delta_offset * (smooth * strength)
}

impl Modifier for HookModifier {
    fn name(&self) -> &str {
        "Hook"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || self.strength <= 1e-6 {
            return Ok(input.clone());
        }
        let mut out = input.clone();
        let radius = self.falloff_radius.max(1e-4);
        let strength = self.strength.clamp(0.0, 1.0);
        let mut verts: Vec<_> = out.vertices.iter().map(|(vk, v)| (vk, v.position)).collect();
        verts.par_iter_mut().for_each(|(_, pos)| {
            *pos = hook_displace(*pos, self.target_center, self.delta_offset, radius, strength);
        });
        for (vk, pos) in verts {
            out.vertices[vk].position = pos;
        }
        out.update_normals();
        Ok(out)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if !self.enabled || self.strength <= 1e-6 {
            return Ok(input.clone());
        }
        if let GeometryPayload::Soa(soa_arc) = input {
            let mut soa = (**soa_arc).clone();
            let radius = self.falloff_radius.max(1e-4);
            let strength = self.strength.clamp(0.0, 1.0);
            let new_positions: Vec<Vec3> = soa_arc
                .positions
                .par_iter()
                .map(|&p| hook_displace(p, self.target_center, self.delta_offset, radius, strength))
                .collect();
            soa.positions = Arc::from(new_positions);
            return Ok(GeometryPayload::Soa(Arc::new(soa)));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::HalfEdge(Arc::new(self.apply(&mesh)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_hook_modifier_when_within_radius_should_displace_vertices() {
        let cube = Primitives::create_cube(1.0);
        let modifier = HookModifier::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 2.0, 1.0);
        let out = modifier.apply(&cube).expect("hook should succeed");
        assert!(out.vertices.values().any(|v| v.position.y > 0.55));
    }
}
