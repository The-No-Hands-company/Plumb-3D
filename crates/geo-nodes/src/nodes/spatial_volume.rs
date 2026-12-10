use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use geo_kernel::mesh_bvh::MeshBvh;

/// Evaluates closest-point distance from each vertex of `Geometry` to `Target` via `MeshBvh`.
#[derive(Debug, Clone)]
pub struct GeometryProximityNode;

impl crate::nodes::traits::sealed::Sealed for GeometryProximityNode {}
impl GeoNodeOp for GeometryProximityNode {
    fn name(&self) -> &str {
        "Geometry Proximity"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::geometry("Target"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::field("Distance"),
            NodeSocket::geometry("Geometry"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(src) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![
                SocketValue::Field(AttributeContainer::new_float(
                    "distance",
                    AttributeDomain::Point,
                    Vec::new(),
                )),
                SocketValue::Geometry(None),
            ]);
        };
        let target = inputs.get(1).and_then(|v| v.as_geometry()).unwrap_or(src);
        let bvh = MeshBvh::build(target);
        let mut distances = Vec::with_capacity(src.vertices.len());
        for (_, v) in &src.vertices {
            let d = bvh
                .closest_point_local(v.position)
                .map(|(pt, _, _)| (pt - v.position).length())
                .unwrap_or(0.0);
            distances.push(d);
        }
        Ok(vec![
            SocketValue::Field(AttributeContainer::new_float(
                "distance",
                AttributeDomain::Point,
                distances,
            )),
            SocketValue::Geometry(Some(src.clone())),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Converts a mesh into a voxel SDF grid and extracts an isosurface `Mesh` via Marching Cubes.
#[derive(Debug, Clone)]
pub struct VolumeToMeshNode {
    pub resolution: i64,
}

impl Default for VolumeToMeshNode {
    fn default() -> Self {
        Self { resolution: 24 }
    }
}

impl crate::nodes::traits::sealed::Sealed for VolumeToMeshNode {}
impl GeoNodeOp for VolumeToMeshNode {
    fn name(&self) -> &str {
        "Volume to Mesh"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Resolution", self.resolution),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Mesh")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        if let Some(grid) = inputs.first().and_then(SocketValue::as_volume) {
            let mut extracted = grid.extract_isosurface(0.0);
            extracted.update_normals();
            return Ok(vec![SocketValue::Geometry(Some(extracted))]);
        }
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let res = inputs
            .get(1)
            .map(|v| v.as_int())
            .unwrap_or(self.resolution)
            .clamp(8, 128) as u32;
        let remeshed = mesh.sculpt_voxel_remesh(res);
        Ok(vec![SocketValue::Geometry(Some(remeshed))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Computes unsigned dihedral angle (radians) for each edge in `Geometry`.
#[derive(Debug, Clone)]
pub struct EdgeAngleNode;

impl crate::nodes::traits::sealed::Sealed for EdgeAngleNode {}
impl GeoNodeOp for EdgeAngleNode {
    fn name(&self) -> &str {
        "Edge Angle"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Inputs
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Unsigned Angle")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_angle",
                AttributeDomain::Edge,
                Vec::new(),
            ))]);
        };
        let mut angles = Vec::with_capacity(mesh.edges.len());
        for (_, edge) in &mesh.edges {
            let he = &mesh.half_edges[edge.half_edge];
            let twin = &mesh.half_edges[he.twin];
            let angle = match (he.face, twin.face) {
                (Some(f0), Some(f1)) => {
                    let n0 = mesh.faces[f0].normal;
                    let n1 = mesh.faces[f1].normal;
                    n0.dot(n1).clamp(-1.0, 1.0).acos()
                }
                _ => 0.0,
            };
            angles.push(angle);
        }
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "edge_angle",
            AttributeDomain::Edge,
            angles,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Distributes deterministic interior points inside a closed mesh volume using `MeshBvh`.
#[derive(Debug, Clone)]
pub struct DistributePointsInVolumeNode;

impl crate::nodes::traits::sealed::Sealed for DistributePointsInVolumeNode {}
impl GeoNodeOp for DistributePointsInVolumeNode {
    fn name(&self) -> &str {
        "Distribute Points in Volume"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::PointOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Mesh"),
            NodeSocket::int("Count", 64),
            NodeSocket::int("Seed", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::points("Points")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        if let Some(grid) = inputs.first().and_then(SocketValue::as_volume) {
            let target_count = inputs.get(1).map(|v| v.as_int()).unwrap_or(64).clamp(1, 4096) as usize;
            let mut seed = (inputs.get(2).map(|v| v.as_int()).unwrap_or(0) as u64).wrapping_add(0x9E37_79B9);
            let (b_min, b_max) = grid.world_bounds();
            let span = b_max - b_min;
            let mut pts = Vec::with_capacity(target_count);
            for _ in 0..(target_count * 16) {
                if pts.len() >= target_count {
                    break;
                }
                let mut next_f = || -> f32 {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed & 0xFFFF) as f32 / 65535.0
                };
                let p = core_math::Vec3::new(
                    b_min.x + span.x * next_f(),
                    b_min.y + span.y * next_f(),
                    b_min.z + span.z * next_f(),
                );
                if grid.sample_density(p) <= 0.0 {
                    let grad = grid.sample_gradient(p);
                    let n = if grad.length_squared() > 1e-6 {
                        grad.normalize()
                    } else {
                        core_math::Vec3::Y
                    };
                    pts.push(PointInstance::new(p, n));
                }
            }
            return Ok(vec![SocketValue::Points(pts)]);
        }
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Points(Vec::new())]);
        };
        if mesh.vertices.is_empty() || mesh.faces.is_empty() {
            return Ok(vec![SocketValue::Points(Vec::new())]);
        }
        let target_count = inputs.get(1).map(|v| v.as_int()).unwrap_or(64).clamp(1, 4096) as usize;
        let seed = inputs.get(2).map(|v| v.as_int()).unwrap_or(0) as u64;

        let mut min = core_math::Vec3::splat(f32::INFINITY);
        let mut max = core_math::Vec3::splat(f32::NEG_INFINITY);
        for v in mesh.vertices.values() {
            min = min.min(v.position);
            max = max.max(v.position);
        }
        let bvh = MeshBvh::build(mesh);
        let mut rng_state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut next_f32 = || -> f32 {
            rng_state = rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((rng_state >> 40) as f32) / ((1_u32 << 24) as f32)
        };

        let mut points = Vec::with_capacity(target_count);
        let max_attempts = target_count * 16;
        for _ in 0..max_attempts {
            if points.len() >= target_count {
                break;
            }
            let p = core_math::Vec3::new(
                min.x + (max.x - min.x) * next_f32(),
                min.y + (max.y - min.y) * next_f32(),
                min.z + (max.z - min.z) * next_f32(),
            );
            if let Some((closest, n, _)) = bvh.closest_point_local(p) {
                if (p - closest).dot(n) <= 0.0 {
                    points.push(PointInstance::new(p, core_math::Vec3::Y));
                }
            }
        }
        Ok(vec![SocketValue::Points(points)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Remaps a scalar `Float` input in `[0, 1]` along piecewise-linear control points.
#[derive(Debug, Clone)]
pub struct FloatCurveNode {
    pub points: Vec<(f32, f32)>,
}

impl Default for FloatCurveNode {
    fn default() -> Self {
        Self {
            points: vec![(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)],
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for FloatCurveNode {}
impl GeoNodeOp for FloatCurveNode {
    fn name(&self) -> &str {
        "Float Curve"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Factor", 1.0),
            NodeSocket::float("Value", 0.5),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Value", 0.5)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let factor = inputs.first().map(|v| v.as_float()).unwrap_or(1.0).clamp(0.0, 1.0);
        let val = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.5);
        let t = val.clamp(0.0, 1.0);
        let curved = if self.points.is_empty() {
            t
        } else if t <= self.points[0].0 {
            self.points[0].1
        } else if t >= self.points[self.points.len() - 1].0 {
            self.points[self.points.len() - 1].1
        } else {
            let mut res = t;
            for w in self.points.windows(2) {
                let (x0, y0) = w[0];
                let (x1, y1) = w[1];
                if t >= x0 && t <= x1 {
                    let span = (x1 - x0).max(1e-6);
                    let u = ((t - x0) / span).clamp(0.0, 1.0);
                    res = y0 + (y1 - y0) * u;
                    break;
                }
            }
            res
        };
        Ok(vec![SocketValue::Float(val + (curved - val) * factor)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Deterministic hash-based White Noise generator producing `Value` in `[0, 1]` and `Color` `Vec3`.
#[derive(Debug, Clone)]
pub struct WhiteNoiseNode;

impl crate::nodes::traits::sealed::Sealed for WhiteNoiseNode {}
impl GeoNodeOp for WhiteNoiseNode {
    fn name(&self) -> &str {
        "White Noise"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Vector", core_math::Vec3::ZERO),
            NodeSocket::float("W", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Value", 0.0),
            NodeSocket::vector("Color", core_math::Vec3::ZERO),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let v = inputs
            .first()
            .map(|s| s.as_vec3())
            .unwrap_or(core_math::Vec3::ZERO);
        let w = inputs.get(1).map(|s| s.as_float()).unwrap_or(0.0);
        let hash_u32 = |x: f32, y: f32, z: f32, salt: u32| -> f32 {
            let mut h = x.to_bits()
                ^ y.to_bits().rotate_left(11)
                ^ z.to_bits().rotate_left(23)
                ^ salt;
            h = h.wrapping_mul(0x27d4_eb2d);
            h ^= h >> 15;
            h = h.wrapping_mul(0x85eb_ca6b);
            (h & 0x00ff_ffff) as f32 / 16_777_215.0
        };
        let r = hash_u32(v.x, v.y, v.z, w.to_bits() ^ 0x1357_9bdf);
        let g = hash_u32(v.x, v.y, v.z, w.to_bits() ^ 0x2468_ace0);
        let b = hash_u32(v.x, v.y, v.z, w.to_bits() ^ 0x9e37_79b9);
        Ok(vec![
            SocketValue::Float(r),
            SocketValue::Vector3(core_math::Vec3::new(r, g, b)),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Pass-through Viewer node for inspecting intermediate geometry and fields in a node graph.
#[derive(Debug, Clone)]
pub struct ViewerNode;

impl crate::nodes::traits::sealed::Sealed for ViewerNode {}
impl GeoNodeOp for ViewerNode {
    fn name(&self) -> &str {
        "Viewer"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Output
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Value", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let geom = inputs.first().and_then(|v| v.as_geometry()).cloned();
        Ok(vec![SocketValue::Geometry(geom)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_geometry_proximity_node_when_offset_mesh_should_measure_positive_distance() {
        let a = Primitives::create_cube(1.0);
        let mut b = Primitives::create_cube(1.0);
        for v in b.vertices.values_mut() {
            v.position.x += 5.0;
        }
        let out = GeometryProximityNode
            .execute(&[
                SocketValue::Geometry(Some(a)),
                SocketValue::Geometry(Some(b)),
            ])
            .expect("proximity execute");
        let dists = match &out[0] {
            SocketValue::Field(attr) => match &attr.data {
                AttributeData::Float(v) => v,
                _ => panic!("expected Float attribute data"),
            },
            _ => panic!("expected Field output"),
        };
        assert!(!dists.is_empty());
        assert!(dists.iter().all(|&d| d >= 3.9));
    }

    #[test]
    fn test_volume_to_mesh_node_when_cube_should_extract_voxel_surface() {
        let cube = Primitives::create_cube(2.0);
        let out = VolumeToMeshNode::default()
            .execute(&[SocketValue::Geometry(Some(cube)), SocketValue::Int(12)])
            .expect("volume to mesh execute");
        let remeshed = out[0].as_geometry().expect("geometry output");
        assert!(!remeshed.faces.is_empty());
    }
}
