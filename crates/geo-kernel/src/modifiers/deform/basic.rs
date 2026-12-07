use crate::geometry_payload::GeometryPayload;
use crate::mesh::{Mesh, MeshError};
use crate::modifiers::stack::Modifier;
use core_math::{Transform, Vec3};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TransformModifier {
    pub transform: Transform,
    pub enabled: bool,
}

impl TransformModifier {
    pub fn new(transform: Transform) -> Self {
        Self {
            transform,
            enabled: true,
        }
    }
}

impl Modifier for TransformModifier {
    fn name(&self) -> &str {
        "Transform"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut output = input.clone();
        for (_, v) in &mut output.vertices {
            v.position = self.transform.transform_point(v.position);
        }
        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if let Some(soa) = input.as_soa() {
            let new_pos: Vec<Vec3> = soa
                .positions
                .iter()
                .map(|&p| self.transform.transform_point(p))
                .collect();
            return Ok(GeometryPayload::from_soa(
                soa.with_deformed_positions(new_pos),
            ));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

/// Displace Modifier (displaces vertices along their normals via noise function)
#[derive(Debug, Clone)]
pub struct DisplaceModifier {
    pub strength: f32,
    pub frequency: f32,
    pub vertex_group: Option<String>,
    pub enabled: bool,
}

impl DisplaceModifier {
    pub fn new(strength: f32, frequency: f32) -> Self {
        Self {
            strength,
            frequency,
            vertex_group: None,
            enabled: true,
        }
    }

    pub fn with_vertex_group(mut self, group: impl Into<String>) -> Self {
        self.vertex_group = Some(group.into());
        self
    }

    /// Fast procedural 3D noise function (sinusoidal harmonic octaves)
    fn procedural_noise(p: Vec3, freq: f32) -> f32 {
        let x = p.x * freq;
        let y = p.y * freq;
        let z = p.z * freq;

        let o1 = (x.sin() + y.cos() + z.sin()) / 3.0;
        let o2 = ((x * 2.1).cos() + (y * 2.1).sin() + (z * 2.1).cos()) / 6.0;
        o1 + o2
    }
}

impl Modifier for DisplaceModifier {
    fn name(&self) -> &str {
        "Displace"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let mut output = input.clone();
        for (vk, v) in &mut output.vertices {
            let n = Self::procedural_noise(v.position, self.frequency);
            let weight = if let Some(ref vg) = self.vertex_group {
                input.get_vertex_weight(vg, vk)
            } else {
                1.0
            };
            v.position += v.normal * (n * self.strength * weight);
        }
        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if self.vertex_group.is_none() {
            if let Some(soa) = input.as_soa() {
                let new_pos: Vec<Vec3> = soa
                    .positions
                    .iter()
                    .enumerate()
                    .map(|(i, &p)| {
                        let n = Self::procedural_noise(p, self.frequency);
                        let norm = soa.normals.get(i).copied().unwrap_or(Vec3::Y);
                        p + norm * (n * self.strength)
                    })
                    .collect();
                return Ok(GeometryPayload::from_soa(
                    soa.with_deformed_positions(new_pos),
                ));
            }
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

/// Classic 3ds Max Taper Modifier (scales cross-section along an axis)
#[derive(Debug, Clone)]
pub struct TaperModifier {
    pub amount: f32,
    pub enabled: bool,
}

impl TaperModifier {
    pub fn new(amount: f32) -> Self {
        Self {
            amount,
            enabled: true,
        }
    }
}

impl Modifier for TaperModifier {
    fn name(&self) -> &str {
        "Taper"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        let aabb = input.compute_aabb();
        let min_y = aabb.min.y;
        let height = (aabb.max.y - min_y).max(0.001);

        let mut output = input.clone();
        for (_, v) in &mut output.vertices {
            let t = ((v.position.y - min_y) / height).clamp(0.0, 1.0);
            let factor = (1.0 + self.amount * t).max(0.01);
            v.position.x *= factor;
            v.position.z *= factor;
        }
        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if let Some(soa) = input.as_soa() {
            let mut min_y = f32::MAX;
            let mut max_y = f32::MIN;
            for &p in soa.positions.iter() {
                min_y = min_y.min(p.y);
                max_y = max_y.max(p.y);
            }
            let height = (max_y - min_y).max(0.001);
            let new_pos: Vec<Vec3> = soa
                .positions
                .iter()
                .map(|&p| {
                    let t = ((p.y - min_y) / height).clamp(0.0, 1.0);
                    let factor = (1.0 + self.amount * t).max(0.01);
                    Vec3::new(p.x * factor, p.y, p.z * factor)
                })
                .collect();
            return Ok(GeometryPayload::from_soa(
                soa.with_deformed_positions(new_pos),
            ));
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}

/// Smooth / Relax Modifier (Laplacian mesh smoothing)
#[derive(Debug, Clone)]
pub struct SmoothModifier {
    pub factor: f32, // [0.0, 1.0] relaxation weight
    pub iterations: u32,
    pub vertex_group: Option<String>,
    pub enabled: bool,
}

impl SmoothModifier {
    pub fn new(factor: f32, iterations: u32) -> Self {
        Self {
            factor: factor.clamp(0.0, 1.0),
            iterations,
            vertex_group: None,
            enabled: true,
        }
    }

    pub fn with_vertex_group(mut self, group: impl Into<String>) -> Self {
        self.vertex_group = Some(group.into());
        self
    }
}

impl Modifier for SmoothModifier {
    fn name(&self) -> &str {
        "Smooth"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }


    fn apply(&self, input: &Mesh) -> Result<Mesh, MeshError> {
        if !self.enabled || self.factor <= 0.0 || self.iterations == 0 || input.vertices.is_empty()
        {
            return Ok(input.clone());
        }

        let mut output = input.clone();
        let vg = self
            .vertex_group
            .as_ref()
            .and_then(|g| input.get_vertex_group(g));

        for _ in 0..self.iterations {
            let mut new_positions = HashMap::with_capacity(output.vertices.len());

            for (vk, v) in &output.vertices {
                let neighbors = output.vertex_neighbors(vk);
                if neighbors.is_empty() {
                    new_positions.insert(vk, v.position);
                    continue;
                }

                let mut neighbor_sum = Vec3::ZERO;
                for &n_key in &neighbors {
                    neighbor_sum += output.vertices[n_key].position;
                }
                let centroid = neighbor_sum / neighbors.len() as f32;

                let mask = vg.map(|g| g.get_weight(vk)).unwrap_or(1.0);
                let effective_factor = self.factor * mask;
                let smoothed_pos = v.position.lerp(centroid, effective_factor);
                new_positions.insert(vk, smoothed_pos);
            }

            for (vk, pos) in new_positions {
                output.vertices[vk].position = pos;
            }
        }

        output.update_normals();
        Ok(output)
    }

    fn evaluate_payload(&self, input: &GeometryPayload) -> Result<GeometryPayload, MeshError> {
        if self.vertex_group.is_none() {
            if let Some(soa) = input.as_soa() {
                if !self.enabled
                    || self.factor <= 0.0
                    || self.iterations == 0
                    || soa.positions.is_empty()
                {
                    return Ok(input.clone());
                }
                let mut positions = soa.positions.to_vec();
                let mut accum = vec![(Vec3::ZERO, 0u32); positions.len()];
                for _ in 0..self.iterations {
                    accum.fill((Vec3::ZERO, 0));
                    for &[i0_u, i1_u, i2_u] in soa.indices.as_chunks::<3>().0 {
                        let (i0, i1, i2) = (i0_u as usize, i1_u as usize, i2_u as usize);
                        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                            continue;
                        }
                        let (p0, p1, p2) = (positions[i0], positions[i1], positions[i2]);
                        accum[i0].0 += p1 + p2;
                        accum[i0].1 += 2;
                        accum[i1].0 += p0 + p2;
                        accum[i1].1 += 2;
                        accum[i2].0 += p0 + p1;
                        accum[i2].1 += 2;
                    }
                    for (idx, pos) in positions.iter_mut().enumerate() {
                        let (sum, count) = accum[idx];
                        if count > 0 {
                            let centroid = sum / count as f32;
                            *pos = pos.lerp(centroid, self.factor);
                        }
                    }
                }
                return Ok(GeometryPayload::from_soa(
                    soa.with_deformed_positions(positions),
                ));
            }
        }
        let mesh = input.to_half_edge_cow()?;
        Ok(GeometryPayload::from_half_edge(self.apply(&mesh)?))
    }
}
