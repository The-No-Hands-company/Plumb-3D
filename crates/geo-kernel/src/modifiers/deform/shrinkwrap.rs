use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::mesh_bvh::MeshBvh;
use crate::modifiers::deform::types::ShrinkwrapMethod;
use crate::modifiers::stack::Modifier;
use core_math::Vec3;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ShrinkwrapModifier {
    pub target_node_name: Option<String>,
    pub target_mesh: Option<Mesh>,
    pub offset: f32,
    pub method: ShrinkwrapMethod,
    pub vertex_group: Option<String>,
    pub enabled: bool,
}

impl Default for ShrinkwrapModifier {
    fn default() -> Self {
        Self::new()
    }
}

impl ShrinkwrapModifier {
    pub fn new() -> Self {
        Self {
            target_node_name: None,
            target_mesh: None,
            offset: 0.0,
            method: ShrinkwrapMethod::NearestSurfacePoint,
            vertex_group: None,
            enabled: true,
        }
    }

    pub fn with_target(mut self, target_mesh: Mesh) -> Self {
        self.target_mesh = Some(target_mesh);
        self
    }

    pub fn with_offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    pub fn with_vertex_group(mut self, group: impl Into<String>) -> Self {
        self.vertex_group = Some(group.into());
        self
    }
}

impl Modifier for ShrinkwrapModifier {
    fn name(&self) -> &str {
        "Shrinkwrap"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }


    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || input.vertices.is_empty() {
            return Ok(input.clone());
        }

        let target = match &self.target_mesh {
            Some(t) if !t.faces.is_empty() => t,
            _ => return Ok(input.clone()),
        };

        let mut output = input.clone();
        let bvh = target.get_or_build_bvh();
        let vg = self
            .vertex_group
            .as_ref()
            .and_then(|g| input.get_vertex_group(g));

        for (vk, v) in &mut output.vertices {
            let weight = vg.map(|g| g.get_weight(vk)).unwrap_or(1.0);
            if weight <= 0.0 {
                continue;
            }

            let projected = self.project_point(v.position, v.normal, target, &bvh);
            v.position = v.position.lerp(projected, weight);
        }

        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if !self.enabled || self.vertex_group.is_some() {
            let mesh = input.to_half_edge_cow()?;
            return Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?));
        }
        let Some(target) = self.target_mesh.as_ref().filter(|t| !t.faces.is_empty()) else {
            return Ok(input.clone());
        };
        if let GeometryPayload::Soa(soa) = input {
            let bvh = target.get_or_build_bvh();
            let mut positions = soa.positions.to_vec();
            for (idx, pos) in positions.iter_mut().enumerate() {
                let norm = soa.normals.get(idx).copied().unwrap_or(Vec3::Y);
                *pos = self.project_point(*pos, norm, target, &bvh);
            }
            return Ok(GeometryPayload::Soa(Arc::new(
                soa.with_deformed_positions(positions),
            )));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

impl ShrinkwrapModifier {
    fn project_point(&self, pos: Vec3, raw_normal: Vec3, target: &Mesh, bvh: &MeshBvh) -> Vec3 {
        match self.method {
            ShrinkwrapMethod::ProjectNormal => {
                let normal = if raw_normal.length_squared() > 1e-4 {
                    raw_normal.normalize()
                } else {
                    Vec3::Y
                };
                let hit_fwd = bvh.raycast_local(pos, normal, false);
                let hit_bwd = bvh.raycast_local(pos, -normal, false);
                let hit = match (hit_fwd, hit_bwd) {
                    (Some((d1, n1, _)), Some((d2, n2, _))) => {
                        if d1 <= d2 {
                            Some((pos + normal * d1, n1))
                        } else {
                            Some((pos - normal * d2, n2))
                        }
                    }
                    (Some((d, n, _)), None) => Some((pos + normal * d, n)),
                    (None, Some((d, n, _))) => Some((pos - normal * d, n)),
                    (None, None) => None,
                };
                if let Some((pt, n)) = hit {
                    pt + n * self.offset
                } else if let Some((pt, norm)) = target.closest_surface_point(pos) {
                    pt + norm * self.offset
                } else {
                    pos
                }
            }
            ShrinkwrapMethod::NearestSurfacePoint => {
                if let Some((pt, norm)) = target.closest_surface_point(pos) {
                    pt + norm * self.offset
                } else {
                    pos
                }
            }
        }
    }
}
