use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use rayon::prelude::*;
use std::sync::Arc;

/// Non-destructive Wave Deform Modifier (Blender Wave):
/// applies animated radial sinusoidal Y displacement from `origin`.
#[derive(Debug, Clone)]
pub struct WaveModifier {
    pub enabled: bool,
    pub height: f32,
    pub width: f32,
    pub phase: f32,
    pub origin: Vec3,
}

impl Default for WaveModifier {
    fn default() -> Self {
        Self {
            enabled: true,
            height: 0.25,
            width: 1.0,
            phase: 0.0,
            origin: Vec3::ZERO,
        }
    }
}

impl WaveModifier {
    #[must_use]
    pub fn new(height: f32, width: f32, phase: f32) -> Self {
        Self {
            enabled: true,
            height,
            width: width.max(1e-4),
            phase,
            origin: Vec3::ZERO,
        }
    }
}

fn wave_displace(pos: Vec3, origin: Vec3, height: f32, width: f32, phase: f32) -> Vec3 {
    let dx = pos.x - origin.x;
    let dz = pos.z - origin.z;
    let r = (dx * dx + dz * dz).sqrt();
    let dy = height * ((r / width) * std::f32::consts::TAU + phase).sin();
    Vec3::new(pos.x, pos.y + dy, pos.z)
}

impl Modifier for WaveModifier {
    fn name(&self) -> &str {
        "Wave"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || self.height.abs() < 1e-6 {
            return Ok(input.clone());
        }
        let mut out = input.clone();
        let width = self.width.max(1e-4);
        let mut verts: Vec<_> = out.vertices.iter().map(|(vk, v)| (vk, v.position)).collect();
        verts
            .par_iter_mut()
            .for_each(|(_, pos)| *pos = wave_displace(*pos, self.origin, self.height, width, self.phase));
        for (vk, pos) in verts {
            out.vertices[vk].position = pos;
        }
        out.update_normals();
        Ok(out)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if !self.enabled || self.height.abs() < 1e-6 {
            return Ok(input.clone());
        }
        if let GeometryPayload::Soa(soa_arc) = input {
            let mut soa = (**soa_arc).clone();
            let width = self.width.max(1e-4);
            let new_positions: Vec<Vec3> = soa_arc
                .positions
                .par_iter()
                .map(|&p| wave_displace(p, self.origin, self.height, width, self.phase))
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
    fn test_wave_modifier_when_applied_to_plane_should_displace_y() {
        let plane = Primitives::create_plane(4.0, 4.0, 4, 4);
        let modifier = WaveModifier::new(0.5, 1.5, 0.25);
        let out = modifier.apply(&plane).expect("wave should succeed");
        assert!(out.vertices.values().any(|v| v.position.y.abs() > 1e-3));
    }
}
