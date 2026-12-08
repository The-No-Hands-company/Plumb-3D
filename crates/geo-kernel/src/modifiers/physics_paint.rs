use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::Vec3;

/// Non-destructive SoftBody mass-spring relaxation modifier.
/// Integrates gravity + edge-length spring constraints across `steps`,
/// pinning vertices with `sculpt_mask > 0.5`.
#[derive(Debug, Clone)]
pub struct SoftBodyModifier {
    pub steps: u32,
    pub gravity: Vec3,
    pub stiffness: f32,
    pub damping: f32,
    pub enabled: bool,
}

impl Default for SoftBodyModifier {
    fn default() -> Self {
        Self {
            steps: 8,
            gravity: Vec3::new(0.0, -9.81, 0.0),
            stiffness: 0.75,
            damping: 0.96,
            enabled: true,
        }
    }
}

impl SoftBodyModifier {
    #[must_use]
    pub fn new(steps: u32, gravity: Vec3, stiffness: f32, damping: f32) -> Self {
        Self {
            steps: steps.clamp(1, 64),
            gravity,
            stiffness: stiffness.clamp(0.0, 1.0),
            damping: damping.clamp(0.0, 1.0),
            enabled: true,
        }
    }
}

impl Modifier for SoftBodyModifier {
    fn name(&self) -> &str {
        "Soft Body"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        if !self.enabled || out.vertices.is_empty() || !self.gravity.is_finite() {
            return Ok(out);
        }
        let steps = self.steps.clamp(1, 64);
        let dt = 1.0 / 60.0;
        let stiffness = if self.stiffness.is_finite() {
            self.stiffness.clamp(0.0, 1.0)
        } else {
            0.75
        };
        let damping = if self.damping.is_finite() {
            self.damping.clamp(0.0, 1.0)
        } else {
            0.96
        };

        let mut rest_edges = Vec::with_capacity(out.edges.len());
        for (_, edge) in &out.edges {
            let he = &out.half_edges[edge.half_edge];
            let p0 = out.vertices[he.origin].position;
            let p1 = out.vertices[he.target].position;
            let rest_len = (p1 - p0).length();
            if rest_len > 1e-6 {
                rest_edges.push((he.origin, he.target, rest_len));
            }
        }

        let vkeys: Vec<_> = out.vertices.keys().collect();
        let mut velocities: std::collections::HashMap<_, Vec3> =
            vkeys.iter().map(|&vk| (vk, Vec3::ZERO)).collect();

        for _ in 0..steps {
            for &vk in &vkeys {
                if let Some(v) = out.vertices.get_mut(vk) {
                    let w = 1.0 - v.sculpt_mask.clamp(0.0, 1.0);
                    if w <= 1e-4 {
                        continue;
                    }
                    if let Some(vel) = velocities.get_mut(&vk) {
                        *vel = (*vel + self.gravity * dt) * damping;
                        v.position += *vel * (dt * w);
                    }
                }
            }
            for &(v0, v1, rest_len) in &rest_edges {
                let p0 = out.vertices[v0].position;
                let p1 = out.vertices[v1].position;
                let w0 = 1.0 - out.vertices[v0].sculpt_mask.clamp(0.0, 1.0);
                let w1 = 1.0 - out.vertices[v1].sculpt_mask.clamp(0.0, 1.0);
                let w_sum = w0 + w1;
                if w_sum <= 1e-6 {
                    continue;
                }
                let diff = p1 - p0;
                let len = diff.length();
                if len <= 1e-6 {
                    continue;
                }
                let corr = diff * (((len - rest_len) / len) * stiffness);
                if let Some(vert0) = out.vertices.get_mut(v0) {
                    vert0.position += corr * (w0 / w_sum);
                }
                if let Some(vert1) = out.vertices.get_mut(v1) {
                    vert1.position -= corr * (w1 / w_sum);
                }
            }
        }
        out.update_normals();
        Ok(out)
    }
}

/// Non-destructive Dynamic Paint canvas modifier that stamps vertex colors from
/// proximity brush spheres `(center, radius, rgba)`.
#[derive(Debug, Clone)]
pub struct DynamicPaintModifier {
    pub brushes: Vec<(Vec3, f32, [f32; 4])>,
    pub blend_strength: f32,
    pub enabled: bool,
}

impl Default for DynamicPaintModifier {
    fn default() -> Self {
        Self {
            brushes: vec![(Vec3::ZERO, 1.0, [0.15, 0.55, 0.95, 1.0])],
            blend_strength: 1.0,
            enabled: true,
        }
    }
}

impl DynamicPaintModifier {
    #[must_use]
    pub fn new(brushes: Vec<(Vec3, f32, [f32; 4])>, blend_strength: f32) -> Self {
        Self {
            brushes,
            blend_strength: blend_strength.clamp(0.0, 1.0),
            enabled: true,
        }
    }
}

impl Modifier for DynamicPaintModifier {
    fn name(&self) -> &str {
        "Dynamic Paint"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut out = input.clone();
        if !self.enabled || self.brushes.is_empty() {
            return Ok(out);
        }
        let strength = if self.blend_strength.is_finite() {
            self.blend_strength.clamp(0.0, 1.0)
        } else {
            1.0
        };
        for v in out.vertices.values_mut() {
            for &(center, radius, brush_col) in &self.brushes {
                if !center.is_finite() || !radius.is_finite() || radius <= 1e-6 {
                    continue;
                }
                let dist = (v.position - center).length();
                if dist < radius {
                    let t = (1.0 - dist / radius) * strength;
                    for c in 0..4 {
                        v.color[c] = v.color[c] + (brush_col[c] - v.color[c]) * t;
                    }
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_soft_body_when_masked_corner_should_sag_free_vertices() {
        let mut plane = Primitives::create_plane(4.0, 4.0, 4, 4);
        let min_x_vk = plane
            .vertices
            .iter()
            .min_by(|a, b| a.1.position.x.total_cmp(&b.1.position.x))
            .map(|(k, _)| k)
            .expect("vertex");
        plane.vertices[min_x_vk].sculpt_mask = 1.0;

        let sb = SoftBodyModifier::default();
        let out = sb.apply(&plane).expect("soft body apply");
        assert!((out.vertices[min_x_vk].position.y - plane.vertices[min_x_vk].position.y).abs() < 1e-5);
        let min_y = out
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::INFINITY, f32::min);
        assert!(min_y < -0.05);
    }

    #[test]
    fn test_dynamic_paint_when_brush_overlaps_should_tint_vertex_colors() {
        let plane = Primitives::create_plane(4.0, 4.0, 4, 4);
        let paint = DynamicPaintModifier::new(vec![(Vec3::ZERO, 2.5, [1.0, 0.0, 0.0, 1.0])], 1.0);
        let out = paint.apply(&plane).expect("dynamic paint apply");
        let any_red = out.vertices.values().any(|v| v.color[0] > 0.99 && v.color[1] < 0.5);
        assert!(any_red);
    }
}
