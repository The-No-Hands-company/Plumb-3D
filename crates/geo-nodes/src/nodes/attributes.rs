use crate::nodes::traits::GeoNodeOp;
use crate::types::*;

/// Captures an evaluated attribute field onto geometry elements (vertices/faces/points)
#[derive(Debug, Clone)]
pub struct CaptureAttributeNode {
    pub attribute_name: String,
    pub domain: AttributeDomain,
}

impl Default for CaptureAttributeNode {
    fn default() -> Self {
        Self {
            attribute_name: "Attribute".to_string(),
            domain: AttributeDomain::Vertex,
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for CaptureAttributeNode {}
impl GeoNodeOp for CaptureAttributeNode {
    fn name(&self) -> &str {
        "Capture Attribute"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::float("Value", 1.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::field("Attribute"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mesh = match inputs.first() {
            Some(SocketValue::Geometry(Some(m))) => m.clone(),
            _ => {
                return Err(NodeGraphError::ExecutionError(
                    "Capture Attribute requires valid input geometry".into(),
                ))
            }
        };

        let val = inputs.get(1).map(|s| s.as_float()).unwrap_or(1.0);
        let vert_count = mesh.vertices.len();
        let field_vals = vec![val; vert_count];

        // Store into mesh as a vertex group
        let mut modified_mesh = mesh;
        let g_idx = modified_mesh.add_vertex_group(&self.attribute_name);
        for vk in modified_mesh.vertices.keys() {
            modified_mesh.vertex_groups[g_idx].set_weight(vk, val);
        }

        let container =
            AttributeContainer::new_float(&self.attribute_name, self.domain, field_vals);

        Ok(vec![
            SocketValue::Geometry(Some(modified_mesh)),
            SocketValue::Field(container),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Transfers / samples attributes from a source geometry to a target geometry based on nearest surface proximity
#[derive(Debug, Clone, Default)]
pub struct TransferAttributeNode {
    pub attribute_name: String,
}

impl crate::nodes::traits::sealed::Sealed for TransferAttributeNode {}
impl GeoNodeOp for TransferAttributeNode {
    fn name(&self) -> &str {
        "Transfer Attribute"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Target Mesh"),
            NodeSocket::geometry("Source Mesh"),
            NodeSocket::field("Source Field"),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::field("Attribute"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let mut target_mesh = match inputs.first() {
            Some(SocketValue::Geometry(Some(m))) => m.clone(),
            _ => {
                return Err(NodeGraphError::ExecutionError(
                    "Target geometry required for attribute transfer".into(),
                ))
            }
        };

        let source_mesh = match inputs.get(1) {
            Some(SocketValue::Geometry(Some(m))) => m,
            _ => {
                return Err(NodeGraphError::ExecutionError(
                    "Source geometry required for attribute transfer".into(),
                ))
            }
        };

        let source_field = inputs.get(2).and_then(|s| s.as_field());

        // For each vertex in target mesh, find closest vertex in source mesh and transfer value
        let mut transferred_floats = Vec::with_capacity(target_mesh.vertices.len());
        let g_name = source_field
            .map(|f| f.name.as_str())
            .unwrap_or("Transferred");
        let g_idx = target_mesh.add_vertex_group(g_name);

        for (tgt_vk, tgt_v) in &target_mesh.vertices {
            let mut nearest_idx = 0;
            let mut best_dist_sq = f32::INFINITY;

            for (src_idx, (_, src_v)) in source_mesh.vertices.iter().enumerate() {
                let d_sq = (tgt_v.position - src_v.position).length_squared();
                if d_sq < best_dist_sq {
                    best_dist_sq = d_sq;
                    nearest_idx = src_idx;
                }
            }

            let val = source_field
                .and_then(|f| f.get_float(nearest_idx))
                .unwrap_or(0.0);
            target_mesh.vertex_groups[g_idx].set_weight(tgt_vk, val);
            transferred_floats.push(val);
        }

        let container =
            AttributeContainer::new_float(g_name, AttributeDomain::Vertex, transferred_floats);

        Ok(vec![
            SocketValue::Geometry(Some(target_mesh)),
            SocketValue::Field(container),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Smooths a per-point `Float` `Field` across 1-ring topological neighbors (`Blur Attribute`).
#[derive(Debug, Clone, Default)]
pub struct BlurAttributeNode;

impl crate::nodes::traits::sealed::Sealed for BlurAttributeNode {}
impl GeoNodeOp for BlurAttributeNode {
    fn name(&self) -> &str {
        "Blur Attribute"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::field("Value"),
            NodeSocket::int("Iterations", 2),
            NodeSocket::float("Weight", 0.5),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Value")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(SocketValue::as_geometry) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let Some(field) = inputs.get(1).and_then(SocketValue::as_field) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::default())]);
        };
        let iters = inputs.get(2).map(SocketValue::as_int).unwrap_or(2).clamp(0, 32) as usize;
        let weight = inputs.get(3).map(SocketValue::as_float).unwrap_or(0.5).clamp(0.0, 1.0);

        let keys: Vec<_> = mesh.vertices.keys().collect();
        let mut idx_map = std::collections::HashMap::with_capacity(keys.len());
        for (i, &vk) in keys.iter().enumerate() {
            idx_map.insert(vk, i);
        }
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); keys.len()];
        for he in mesh.half_edges.values() {
            if let (Some(&a), Some(&b)) = (idx_map.get(&he.origin), idx_map.get(&he.target)) {
                adj[a].push(b);
            }
        }

        let mut vals: Vec<f32> = (0..keys.len())
            .map(|i| field.get_float(i).unwrap_or(0.0))
            .collect();
        let mut next_vals = vals.clone();

        for _ in 0..iters {
            for (i, nbrs) in adj.iter().enumerate() {
                if nbrs.is_empty() {
                    next_vals[i] = vals[i];
                    continue;
                }
                let avg: f32 = nbrs.iter().map(|&n| vals[n]).sum::<f32>() / (nbrs.len() as f32);
                next_vals[i] = vals[i] * (1.0 - weight) + avg * weight;
            }
            std::mem::swap(&mut vals, &mut next_vals);
        }

        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            field.name.clone(),
            AttributeDomain::Point,
            vals,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blur_attribute_node_when_spike_should_smooth_neighbors() {
        let cube = geo_kernel::Primitives::create_cube(2.0);
        let mut vals = vec![0.0_f32; cube.vertices.len()];
        vals[0] = 8.0;
        let field = AttributeContainer::new_float("heat", AttributeDomain::Point, vals);
        let node = BlurAttributeNode;
        let out = node
            .execute(&[
                SocketValue::Geometry(Some(cube)),
                SocketValue::Field(field),
                SocketValue::Int(2),
                SocketValue::Float(0.5),
            ])
            .expect("blur execute");
        let blurred = out[0].as_field().expect("field out");
        assert!(blurred.get_float(0).unwrap_or(8.0) < 8.0);
    }
}
