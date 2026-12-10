use crate::nodes::traits::{sealed, GeoNodeOp};
use crate::types::*;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// 1. ClampNode
// ---------------------------------------------------------------------------

/// Clamps a float value between `Min` and `Max`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClampNode {
    pub default_value: f32,
    pub default_min: f32,
    pub default_max: f32,
}

impl ClampNode {
    #[must_use]
    pub fn new(default_value: f32, default_min: f32, default_max: f32) -> Self {
        Self {
            default_value,
            default_min,
            default_max,
        }
    }
}

impl sealed::Sealed for ClampNode {}
impl GeoNodeOp for ClampNode {
    fn name(&self) -> &str {
        "Clamp"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Value", self.default_value),
            NodeSocket::float("Min", self.default_min),
            NodeSocket::float("Max", self.default_max),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Result", 0.0)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let val = inputs
            .first()
            .map(|v| v.as_float())
            .unwrap_or(self.default_value);
        let min_v = inputs.get(1).map(|v| v.as_float()).unwrap_or(self.default_min);
        let max_v = inputs.get(2).map(|v| v.as_float()).unwrap_or(self.default_max);
        let (lo, hi) = if min_v <= max_v {
            (min_v, max_v)
        } else {
            (max_v, min_v)
        };
        Ok(vec![SocketValue::Float(val.clamp(lo, hi))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 2. MapRangeNode
// ---------------------------------------------------------------------------

/// Remaps a scalar value from `[From Min, From Max]` to `[To Min, To Max]`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapRangeNode {
    pub clamp: bool,
}

impl Default for MapRangeNode {
    fn default() -> Self {
        Self { clamp: true }
    }
}

impl sealed::Sealed for MapRangeNode {}
impl GeoNodeOp for MapRangeNode {
    fn name(&self) -> &str {
        "Map Range"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("Value", 0.5),
            NodeSocket::float("From Min", 0.0),
            NodeSocket::float("From Max", 1.0),
            NodeSocket::float("To Min", 0.0),
            NodeSocket::float("To Max", 1.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Result", 0.5)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let value = inputs.first().map(|v| v.as_float()).unwrap_or(0.5);
        let from_min = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        let from_max = inputs.get(2).map(|v| v.as_float()).unwrap_or(1.0);
        let to_min = inputs.get(3).map(|v| v.as_float()).unwrap_or(0.0);
        let to_max = inputs.get(4).map(|v| v.as_float()).unwrap_or(1.0);

        let denom = from_max - from_min;
        if denom.abs() < 1e-8 {
            return Ok(vec![SocketValue::Float(to_min)]);
        }

        let mut t = (value - from_min) / denom;
        if self.clamp {
            t = t.clamp(0.0, 1.0);
        }
        let mapped = to_min + t * (to_max - to_min);
        Ok(vec![SocketValue::Float(mapped)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 3. CompareNode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CompareOp {
    #[default]
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    Equal,
    NotEqual,
}

impl CompareOp {
    #[must_use]
    pub fn evaluate(self, a: f32, b: f32, epsilon: f32) -> bool {
        match self {
            CompareOp::GreaterThan => a > b,
            CompareOp::LessThan => a < b,
            CompareOp::GreaterOrEqual => a >= b,
            CompareOp::LessOrEqual => a <= b,
            CompareOp::Equal => (a - b).abs() <= epsilon.max(0.0),
            CompareOp::NotEqual => (a - b).abs() > epsilon.max(0.0),
        }
    }
}

/// Compares two floats and outputs a boolean result.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompareNode {
    pub op: CompareOp,
}

impl CompareNode {
    #[must_use]
    pub fn new(op: CompareOp) -> Self {
        Self { op }
    }
}

impl sealed::Sealed for CompareNode {}
impl GeoNodeOp for CompareNode {
    fn name(&self) -> &str {
        "Compare"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::float("A", 0.0),
            NodeSocket::float("B", 0.0),
            NodeSocket::float("Epsilon", 0.001),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::boolean("Result", false)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let a = inputs.first().map(|v| v.as_float()).unwrap_or(0.0);
        let b = inputs.get(1).map(|v| v.as_float()).unwrap_or(0.0);
        let eps = inputs.get(2).map(|v| v.as_float()).unwrap_or(0.001);
        Ok(vec![SocketValue::Boolean(self.op.evaluate(a, b, eps))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 4. BooleanMathNode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BooleanOp {
    #[default]
    And,
    Or,
    Not,
    Xor,
    Nand,
    Nor,
}

impl BooleanOp {
    #[must_use]
    pub fn evaluate(self, a: bool, b: bool) -> bool {
        match self {
            BooleanOp::And => a && b,
            BooleanOp::Or => a || b,
            BooleanOp::Not => !a,
            BooleanOp::Xor => a ^ b,
            BooleanOp::Nand => !(a && b),
            BooleanOp::Nor => !(a || b),
        }
    }
}

/// Performs boolean logic operations (`And`, `Or`, `Not`, `Xor`, `Nand`, `Nor`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BooleanMathNode {
    pub op: BooleanOp,
}

impl BooleanMathNode {
    #[must_use]
    pub fn new(op: BooleanOp) -> Self {
        Self { op }
    }
}

impl sealed::Sealed for BooleanMathNode {}
impl GeoNodeOp for BooleanMathNode {
    fn name(&self) -> &str {
        "Boolean Math"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::boolean("A", false),
            NodeSocket::boolean("B", false),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::boolean("Boolean", false)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let a = inputs.first().map(|v| v.as_bool()).unwrap_or(false);
        let b = inputs.get(1).map(|v| v.as_bool()).unwrap_or(false);
        Ok(vec![SocketValue::Boolean(self.op.evaluate(a, b))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

// ---------------------------------------------------------------------------
// 5. SwitchNode
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SwitchDataType {
    #[default]
    Geometry,
    Float,
    Vector3,
    Boolean,
}

/// Selects between `False` and `True` inputs based on a boolean `Switch` condition.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwitchNode {
    pub data_type: SwitchDataType,
}

impl SwitchNode {
    #[must_use]
    pub fn new(data_type: SwitchDataType) -> Self {
        Self { data_type }
    }
}

impl sealed::Sealed for SwitchNode {}
impl GeoNodeOp for SwitchNode {
    fn name(&self) -> &str {
        "Switch"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        let (false_sock, true_sock) = match self.data_type {
            SwitchDataType::Geometry => {
                (NodeSocket::geometry("False"), NodeSocket::geometry("True"))
            }
            SwitchDataType::Float => (
                NodeSocket::float("False", 0.0),
                NodeSocket::float("True", 1.0),
            ),
            SwitchDataType::Vector3 => (
                NodeSocket::vector("False", Vec3::ZERO),
                NodeSocket::vector("True", Vec3::ONE),
            ),
            SwitchDataType::Boolean => (
                NodeSocket::boolean("False", false),
                NodeSocket::boolean("True", true),
            ),
        };
        vec![NodeSocket::boolean("Switch", false), false_sock, true_sock]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        let out_sock = match self.data_type {
            SwitchDataType::Geometry => NodeSocket::geometry("Output"),
            SwitchDataType::Float => NodeSocket::float("Output", 0.0),
            SwitchDataType::Vector3 => NodeSocket::vector("Output", Vec3::ZERO),
            SwitchDataType::Boolean => NodeSocket::boolean("Output", false),
        };
        vec![out_sock]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let condition = inputs.first().map(|v| v.as_bool()).unwrap_or(false);
        let selected = if condition {
            inputs.get(2).cloned()
        } else {
            inputs.get(1).cloned()
        };

        let fallback = match self.data_type {
            SwitchDataType::Geometry => SocketValue::Geometry(None),
            SwitchDataType::Float => SocketValue::Float(0.0),
            SwitchDataType::Vector3 => SocketValue::Vector3(Vec3::ZERO),
            SwitchDataType::Boolean => SocketValue::Boolean(false),
        };

        Ok(vec![selected.unwrap_or(fallback)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Piecewise-linear Color Ramp node mapping a `[0, 1]` factor to an RGBA color & alpha.
#[derive(Debug, Clone)]
pub struct ColorRampNode {
    pub stops: Vec<(f32, [f32; 4])>,
}

impl Default for ColorRampNode {
    fn default() -> Self {
        Self {
            stops: vec![(0.0, [0.0, 0.0, 0.0, 1.0]), (1.0, [1.0, 1.0, 1.0, 1.0])],
        }
    }
}

impl ColorRampNode {
    #[must_use]
    pub fn evaluate_rgba(&self, t: f32) -> [f32; 4] {
        if self.stops.is_empty() {
            return [t.clamp(0.0, 1.0); 4];
        }
        let x = t.clamp(0.0, 1.0);
        if x <= self.stops[0].0 {
            return self.stops[0].1;
        }
        for win in self.stops.windows(2) {
            let (t0, c0) = win[0];
            let (t1, c1) = win[1];
            if x <= t1 {
                let span = (t1 - t0).max(1e-6);
                let f = ((x - t0) / span).clamp(0.0, 1.0);
                return [
                    c0[0] + (c1[0] - c0[0]) * f,
                    c0[1] + (c1[1] - c0[1]) * f,
                    c0[2] + (c1[2] - c0[2]) * f,
                    c0[3] + (c1[3] - c0[3]) * f,
                ];
            }
        }
        self.stops[self.stops.len() - 1].1
    }
}

impl sealed::Sealed for ColorRampNode {}
impl GeoNodeOp for ColorRampNode {
    fn name(&self) -> &str {
        "Color Ramp"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Fac", 0.5)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Color", core_math::Vec3::splat(0.5)),
            NodeSocket::float("Alpha", 1.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let fac = inputs.first().map(SocketValue::as_float).unwrap_or(0.5);
        let rgba = self.evaluate_rgba(fac);
        Ok(vec![
            SocketValue::Vector3(core_math::Vec3::new(rgba[0], rgba[1], rgba[2])),
            SocketValue::Float(rgba[3]),
        ])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Procedural Repeat Zone executing an embedded `GeoNodeGraph` `Iterations` times,
/// feeding each iteration's output geometry into the next iteration's `GroupInputNode`.
#[derive(Debug, Clone, Default)]
pub struct RepeatZoneNode {
    pub body: Option<crate::graph::GeoNodeGraph>,
}

impl RepeatZoneNode {
    #[must_use]
    pub fn with_body(body: crate::graph::GeoNodeGraph) -> Self {
        Self { body: Some(body) }
    }
}

impl sealed::Sealed for RepeatZoneNode {}
impl GeoNodeOp for RepeatZoneNode {
    fn name(&self) -> &str {
        "Repeat Zone"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Iterations", 1),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut current) = inputs.first().and_then(SocketValue::as_geometry).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let iterations = inputs.get(1).map(SocketValue::as_int).unwrap_or(1).clamp(0, 64) as usize;
        let Some(body_template) = &self.body else {
            return Ok(vec![SocketValue::Geometry(Some(current))]);
        };

        for _ in 0..iterations {
            let mut body = body_template.clone();
            for (_, node) in &mut body.nodes {
                if let Some(any) = node.op.as_any_mut() {
                    if let Some(group_in) = any.downcast_mut::<crate::nodes::GroupInputNode>() {
                        group_in.input_mesh = Some(current.clone());
                    }
                }
            }
            if let Some(next_mesh) = body.evaluate()? {
                current = next_mesh;
            }
        }

        Ok(vec![SocketValue::Geometry(Some(current))])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Stateful Simulation Zone node that steps a nested `GeoNodeGraph` `body` (when provided)
/// over `Steps` iterations, or falls back to vertex integration with `Delta Time`, `Acceleration`,
/// and `Damping`.
#[derive(Debug, Clone)]
pub struct SimulationZoneNode {
    pub steps: i64,
    pub delta_time: f32,
    pub damping: f32,
    pub body: Option<crate::graph::GeoNodeGraph>,
}

impl Default for SimulationZoneNode {
    fn default() -> Self {
        Self {
            steps: 10,
            delta_time: 1.0 / 60.0,
            damping: 0.98,
            body: None,
        }
    }
}

impl sealed::Sealed for SimulationZoneNode {}
impl GeoNodeOp for SimulationZoneNode {
    fn name(&self) -> &str {
        "Simulation Zone"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Steps", self.steps),
            NodeSocket::float("Delta Time", self.delta_time),
            NodeSocket::vector("Acceleration", core_math::Vec3::new(0.0, -9.81, 0.0)),
            NodeSocket::float("Damping", self.damping),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let steps = inputs.get(1).map(|v| v.as_int()).unwrap_or(self.steps).clamp(0, 500) as usize;
        let dt = inputs
            .get(2)
            .map(|v| v.as_float())
            .unwrap_or(self.delta_time)
            .clamp(0.0, 0.2);
        let accel = inputs
            .get(3)
            .map(|v| v.as_vec3())
            .unwrap_or(core_math::Vec3::new(0.0, -9.81, 0.0));
        let damping = inputs
            .get(4)
            .map(|v| v.as_float())
            .unwrap_or(self.damping)
            .clamp(0.0, 1.0);

        if steps == 0 {
            return Ok(vec![SocketValue::Geometry(Some(mesh))]);
        }

        if let Some(body_template) = &self.body {
            for _ in 0..steps {
                let mut body = body_template.clone();
                for (_, node) in &mut body.nodes {
                    if let Some(any) = node.op.as_any_mut() {
                        if let Some(group_in) = any.downcast_mut::<crate::nodes::GroupInputNode>() {
                            group_in.input_mesh = Some(mesh.clone());
                        }
                    }
                }
                if let Some(next_mesh) = {
                    body.mark_dirty();
                    body.evaluate()?
                } {
                    mesh = next_mesh;
                }
            }
            return Ok(vec![SocketValue::Geometry(Some(mesh))]);
        }

        if dt <= 0.0 || !accel.is_finite() {
            return Ok(vec![SocketValue::Geometry(Some(mesh))]);
        }

        let keys: Vec<_> = mesh.vertices.keys().collect();
        let mut velocities = vec![core_math::Vec3::ZERO; keys.len()];
        for _ in 0..steps {
            for (idx, &vk) in keys.iter().enumerate() {
                if let Some(v) = mesh.vertices.get_mut(vk) {
                    let pin_weight = 1.0 - v.sculpt_mask.clamp(0.0, 1.0);
                    velocities[idx] = (velocities[idx] + accel * dt) * damping;
                    v.position += velocities[idx] * (dt * pin_weight);
                }
            }
        }
        mesh.update_normals();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Evaluates a nested `GeoNodeGraph` `body` independently for each connected mesh island
/// and merges the resulting geometry back into a single `Mesh`.
#[derive(Debug, Clone, Default)]
pub struct ForEachElementZoneNode {
    pub body: Option<crate::graph::GeoNodeGraph>,
}

impl sealed::Sealed for ForEachElementZoneNode {}
impl GeoNodeOp for ForEachElementZoneNode {
    fn name(&self) -> &str {
        "For Each Element Zone"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let Some(body_template) = &self.body else {
            return Ok(vec![SocketValue::Geometry(Some(mesh.clone()))]);
        };
        let islands = extract_connected_islands(mesh);
        let mut results = Vec::with_capacity(islands.len());
        for island in islands {
            let mut body = body_template.clone();
            for (_, node) in &mut body.nodes {
                if let Some(any) = node.op.as_any_mut() {
                    if let Some(group_in) = any.downcast_mut::<crate::nodes::GroupInputNode>() {
                        group_in.input_mesh = Some(island.clone());
                    }
                }
            }
            if let Some(out) = {
                body.mark_dirty();
                body.evaluate()?
            } {
                results.push(out);
            }
        }
        if results.is_empty() {
            return Ok(vec![SocketValue::Geometry(None)]);
        }
        Ok(vec![SocketValue::Geometry(Some(
            geo_kernel::merge_meshes(&results),
        ))])
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

fn extract_connected_islands(mesh: &geo_kernel::Mesh) -> Vec<geo_kernel::Mesh> {
    use std::collections::{HashMap, HashSet, VecDeque};

    let mut vert_to_faces: HashMap<geo_kernel::VertexKey, Vec<geo_kernel::FaceKey>> =
        HashMap::new();
    for fk in mesh.faces.keys() {
        for vk in mesh.face_vertices(fk) {
            vert_to_faces.entry(vk).or_default().push(fk);
        }
    }

    let mut visited: HashSet<geo_kernel::FaceKey> = HashSet::with_capacity(mesh.faces.len());
    let mut islands = Vec::new();
    for start_fk in mesh.faces.keys() {
        if !visited.insert(start_fk) {
            continue;
        }
        let mut queue = VecDeque::new();
        queue.push_back(start_fk);
        let mut comp_faces = Vec::new();
        while let Some(fk) = queue.pop_front() {
            comp_faces.push(fk);
            for vk in mesh.face_vertices(fk) {
                if let Some(adj) = vert_to_faces.get(&vk) {
                    for &nfk in adj {
                        if visited.insert(nfk) {
                            queue.push_back(nfk);
                        }
                    }
                }
            }
        }
        let mut sub = geo_kernel::Mesh::new();
        let mut v_map: HashMap<geo_kernel::VertexKey, geo_kernel::VertexKey> = HashMap::new();
        for fk in comp_faces {
            let vks = mesh.face_vertices(fk);
            let mut new_vks = Vec::with_capacity(vks.len());
            for vk in vks {
                let nvk = *v_map.entry(vk).or_insert_with(|| {
                    let v = &mesh.vertices[vk];
                    sub.add_vertex_with_uv(v.position, v.uv)
                });
                new_vks.push(nvk);
            }
            let _ = sub.add_face(&new_vks);
        }
        sub.update_normals();
        islands.push(sub);
    }
    islands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_node_when_out_of_bounds_should_clamp_to_range() {
        let node = ClampNode::default();
        let out = node
            .execute(&[
                SocketValue::Float(2.5),
                SocketValue::Float(0.0),
                SocketValue::Float(1.0),
            ])
            .expect("clamp execute");
        assert!((out[0].as_float() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_map_range_node_when_clamped_should_remap_linearly() {
        let node = MapRangeNode::default();
        let out = node
            .execute(&[
                SocketValue::Float(0.5),
                SocketValue::Float(0.0),
                SocketValue::Float(1.0),
                SocketValue::Float(10.0),
                SocketValue::Float(20.0),
            ])
            .expect("map range execute");
        assert!((out[0].as_float() - 15.0).abs() < 1e-6);
    }

    #[test]
    fn test_compare_node_when_equal_within_epsilon_should_return_true() {
        let node = CompareNode::new(CompareOp::Equal);
        let out = node
            .execute(&[
                SocketValue::Float(1.0005),
                SocketValue::Float(1.0),
                SocketValue::Float(0.01),
            ])
            .expect("compare execute");
        assert!(out[0].as_bool());
    }

    #[test]
    fn test_boolean_math_node_when_xor_should_return_exclusive_or() {
        let node = BooleanMathNode::new(BooleanOp::Xor);
        let out = node
            .execute(&[SocketValue::Boolean(true), SocketValue::Boolean(false)])
            .expect("boolean math execute");
        assert!(out[0].as_bool());
    }

    #[test]
    fn test_switch_node_when_true_should_select_true_branch() {
        let node = SwitchNode::new(SwitchDataType::Float);
        let out = node
            .execute(&[
                SocketValue::Boolean(true),
                SocketValue::Float(10.0),
                SocketValue::Float(42.0),
            ])
            .expect("switch execute");
        assert!((out[0].as_float() - 42.0).abs() < 1e-6);
    }

    #[test]
    fn test_color_ramp_node_when_midpoint_should_interpolate_rgb() {
        let node = ColorRampNode::default();
        let out = node
            .execute(&[SocketValue::Float(0.25)])
            .expect("color ramp execute");
        let rgb = out[0].as_vec3();
        assert!((rgb.x - 0.25).abs() < 1e-6);
        assert!((out[1].as_float() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_simulation_zone_when_body_graph_given_should_step_statefully() {
        let mut body = crate::graph::GeoNodeGraph::new();
        let gin = body.add_node(Box::new(crate::nodes::GroupInputNode::default()), [0.0, 0.0]);
        let xform = body.add_node(Box::new(crate::nodes::TransformGeometryNode), [150.0, 0.0]);
        if let Some(n) = body.nodes.get_mut(xform) {
            n.input_sockets[1].value = SocketValue::Vector3(core_math::Vec3::new(1.0, 0.0, 0.0));
        }
        let gout = body.add_node(Box::new(crate::nodes::GroupOutputNode), [300.0, 0.0]);
        body.output_node = Some(gout);
        body.link(gin, 0, xform, 0).expect("link1");
        body.link(xform, 0, gout, 0).expect("link2");

        let sim = SimulationZoneNode {
            steps: 3,
            body: Some(body),
            ..Default::default()
        };
        let cube = geo_kernel::Primitives::create_cube(1.0);
        let orig_x: f32 = cube.vertices.values().map(|v| v.position.x).sum::<f32>()
            / cube.vertices.len() as f32;
        let out = sim
            .execute(&[SocketValue::Geometry(Some(cube)), SocketValue::Int(3)])
            .expect("sim body");
        let res = out[0].as_geometry().expect("mesh");
        let new_x: f32 = res.vertices.values().map(|v| v.position.x).sum::<f32>()
            / res.vertices.len() as f32;
        assert!((new_x - orig_x - 3.0).abs() < 1e-4);
    }

    #[test]
    fn test_for_each_element_zone_when_two_islands_should_process_each_independently() {
        let a = geo_kernel::Primitives::create_cube(1.0);
        let mut b = geo_kernel::Primitives::create_cube(1.0);
        for v in b.vertices.values_mut() {
            v.position.x += 5.0;
        }
        let combined = geo_kernel::merge_meshes(&[a, b]);

        let mut body = crate::graph::GeoNodeGraph::new();
        let gin = body.add_node(Box::new(crate::nodes::GroupInputNode::default()), [0.0, 0.0]);
        let xform = body.add_node(Box::new(crate::nodes::TransformGeometryNode), [150.0, 0.0]);
        if let Some(n) = body.nodes.get_mut(xform) {
            n.input_sockets[1].value = SocketValue::Vector3(core_math::Vec3::new(0.0, 2.0, 0.0));
        }
        let gout = body.add_node(Box::new(crate::nodes::GroupOutputNode), [300.0, 0.0]);
        body.output_node = Some(gout);
        body.link(gin, 0, xform, 0).expect("link1");
        body.link(xform, 0, gout, 0).expect("link2");

        let node = ForEachElementZoneNode { body: Some(body) };
        let out = node
            .execute(&[SocketValue::Geometry(Some(combined))])
            .expect("for_each");
        let res = out[0].as_geometry().expect("merged mesh");
        assert_eq!(res.faces.len(), 12);
        let avg_y: f32 =
            res.vertices.values().map(|v| v.position.y).sum::<f32>() / res.vertices.len() as f32;
        assert!((avg_y - 2.0).abs() < 1e-4);
    }
}
