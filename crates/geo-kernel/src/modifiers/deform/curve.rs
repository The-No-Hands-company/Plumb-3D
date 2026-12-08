use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::deform::types::DeformAxis;
use crate::modifiers::stack::Modifier;
use crate::spline::Spline;
use core_math::Vec3;
use std::sync::Arc;

/// Deforms a mesh along a 3D Bézier spline (Blender Curve Modifier / 3ds Max PathDeform)
#[derive(Debug, Clone)]
pub struct CurveModifier {
    pub spline: Spline,
    pub deform_axis: DeformAxis,
    pub vertex_group: Option<String>,
    pub target_curve: Option<String>,
    pub enabled: bool,
}

impl CurveModifier {
    pub fn new(spline: Spline) -> Self {
        Self {
            spline,
            deform_axis: DeformAxis::Y,
            vertex_group: None,
            target_curve: None,
            enabled: true,
        }
    }
}

impl Modifier for CurveModifier {
    fn name(&self) -> &str {
        "Curve (Spline Deform)"
    }


    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut output = input.clone();
        if self.spline.points.len() < 2 {
            return Ok(output);
        }

        let mut min_coord = f32::INFINITY;
        let mut max_coord = f32::NEG_INFINITY;
        for (_, v) in &input.vertices {
            let c = match self.deform_axis {
                DeformAxis::X => v.position.x,
                DeformAxis::Y => v.position.y,
                DeformAxis::Z => v.position.z,
            };
            min_coord = min_coord.min(c);
            max_coord = max_coord.max(c);
        }

        let range = (max_coord - min_coord).max(1e-4);
        let vg = self
            .vertex_group
            .as_ref()
            .and_then(|name| input.get_vertex_group(name));

        // Precompute a gimbal-free Parallel-Transport (Bishop) frame table along the spline
        const FRAME_STEPS: usize = 64;
        let mut frames = Vec::with_capacity(FRAME_STEPS + 1);
        let (_, t0) = self.spline.eval(0.0);
        let mut prev_fwd = if t0.length_squared() > 1e-4 {
            t0.normalize()
        } else {
            Vec3::Z
        };
        let seed_ref = if prev_fwd.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let mut prev_normal = prev_fwd.cross(seed_ref).normalize_or_zero();
        for s in 0..=FRAME_STEPS {
            let u = s as f32 / FRAME_STEPS as f32;
            let (pos, tan) = self.spline.eval(u);
            let fwd = if tan.length_squared() > 1e-4 {
                tan.normalize()
            } else {
                prev_fwd
            };
            let rot = core_math::Quat::from_rotation_arc(prev_fwd, fwd);
            let normal = (rot * prev_normal).normalize_or_zero();
            let up = fwd.cross(normal).normalize_or_zero();
            frames.push((pos, normal, up));
            prev_fwd = fwd;
            prev_normal = normal;
        }

        for (vk, v) in &mut output.vertices {
            let coord = match self.deform_axis {
                DeformAxis::X => v.position.x,
                DeformAxis::Y => v.position.y,
                DeformAxis::Z => v.position.z,
            };
            let u = ((coord - min_coord) / range).clamp(0.0, 1.0);
            let f_idx = u * FRAME_STEPS as f32;
            let i0 = (f_idx.floor() as usize).min(FRAME_STEPS - 1);
            let frac = f_idx - i0 as f32;
            let (p0, n0, u0) = frames[i0];
            let (p1, n1, u1) = frames[i0 + 1];
            let pos = p0.lerp(p1, frac);
            let normal = n0.lerp(n1, frac).normalize_or_zero();
            let up = u0.lerp(u1, frac).normalize_or_zero();

            let (offset_a, offset_b) = match self.deform_axis {
                DeformAxis::X => (v.position.y, v.position.z),
                DeformAxis::Y => (v.position.x, v.position.z),
                DeformAxis::Z => (v.position.x, v.position.y),
            };

            let deformed = pos + normal * offset_a + up * offset_b;
            let mask = vg.map(|g| g.get_weight(vk)).unwrap_or(1.0);
            v.position = v.position.lerp(deformed, mask);
        }

        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if !self.enabled || self.spline.points.len() < 2 || self.vertex_group.is_some() {
            let mesh = input.to_half_edge_cow()?;
            return Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?));
        }
        if let GeometryPayload::Soa(soa) = input {
            let mut min_coord = f32::INFINITY;
            let mut max_coord = f32::NEG_INFINITY;
            for &p in soa.positions.iter() {
                let c = match self.deform_axis {
                    DeformAxis::X => p.x,
                    DeformAxis::Y => p.y,
                    DeformAxis::Z => p.z,
                };
                min_coord = min_coord.min(c);
                max_coord = max_coord.max(c);
            }
            let range = (max_coord - min_coord).max(1e-4);
            let world_up = Vec3::Y;
            let mut positions = soa.positions.to_vec();
            for p in &mut positions {
                let coord = match self.deform_axis {
                    DeformAxis::X => p.x,
                    DeformAxis::Y => p.y,
                    DeformAxis::Z => p.z,
                };
                let u = ((coord - min_coord) / range).clamp(0.0, 1.0);
                let (pos, tangent) = self.spline.eval(u);
                let (offset_a, offset_b) = match self.deform_axis {
                    DeformAxis::X => (p.y, p.z),
                    DeformAxis::Y => (p.x, p.z),
                    DeformAxis::Z => (p.x, p.y),
                };
                let forward = if tangent.length_squared() > 1e-4 {
                    tangent.normalize()
                } else {
                    Vec3::Z
                };
                let right = forward.cross(world_up).normalize_or_zero();
                let up = if right.length_squared() > 1e-4 {
                    right.cross(forward).normalize()
                } else {
                    world_up
                };
                let normal = if right.length_squared() > 1e-4 {
                    right
                } else {
                    Vec3::X
                };
                *p = pos + normal * offset_a + up * offset_b;
            }
            return Ok(GeometryPayload::Soa(Arc::new(
                soa.with_deformed_positions(positions),
            )));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}
