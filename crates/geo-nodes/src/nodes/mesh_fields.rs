use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::Vec3;
use geo_kernel::mesh_bvh::MeshBvh;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(Copy, Clone, PartialEq)]
struct DijkstraState {
    cost: f32,
    idx: usize,
}

impl Eq for DijkstraState {}

impl Ord for DijkstraState {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.total_cmp(&self.cost)
    }
}

impl PartialOrd for DijkstraState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Computes Dijkstra geodesic edge-path distances from `Start Index` across `Geometry`.
#[derive(Debug, Clone)]
pub struct ShortestEdgePathsNode;

impl crate::nodes::traits::sealed::Sealed for ShortestEdgePathsNode {}
impl GeoNodeOp for ShortestEdgePathsNode {
    fn name(&self) -> &str {
        "Shortest Edge Paths"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::int("Start Index", 0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::field("Total Cost")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mesh) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_path_cost",
                AttributeDomain::Point,
                Vec::new(),
            ))]);
        };
        let n = mesh.vertices.len();
        if n == 0 {
            return Ok(vec![SocketValue::Field(AttributeContainer::new_float(
                "edge_path_cost",
                AttributeDomain::Point,
                Vec::new(),
            ))]);
        }
        let start = (inputs.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize).min(n - 1);

        let vkeys: Vec<_> = mesh.vertices.keys().collect();
        let key_to_idx: HashMap<_, usize> = vkeys
            .iter()
            .enumerate()
            .map(|(i, &k)| (k, i))
            .collect();
        let mut adj = vec![Vec::new(); n];
        for (_, edge) in &mesh.edges {
            let he = &mesh.half_edges[edge.half_edge];
            if let (Some(&u), Some(&v)) = (key_to_idx.get(&he.origin), key_to_idx.get(&he.target)) {
                let w = (mesh.vertices[he.target].position - mesh.vertices[he.origin].position).length();
                adj[u].push((v, w));
                adj[v].push((u, w));
            }
        }

        let mut dist = vec![f32::INFINITY; n];
        dist[start] = 0.0;
        let mut heap = BinaryHeap::new();
        heap.push(DijkstraState {
            cost: 0.0,
            idx: start,
        });

        while let Some(DijkstraState { cost, idx }) = heap.pop() {
            if cost > dist[idx] {
                continue;
            }
            for &(next, w) in &adj[idx] {
                let next_cost = cost + w;
                if next_cost < dist[next] {
                    dist[next] = next_cost;
                    heap.push(DijkstraState {
                        cost: next_cost,
                        idx: next,
                    });
                }
            }
        }

        for d in &mut dist {
            if !d.is_finite() {
                *d = 0.0;
            }
        }
        Ok(vec![SocketValue::Field(AttributeContainer::new_float(
            "edge_path_cost",
            AttributeDomain::Point,
            dist,
        ))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Samples the nearest surface position and normal on `Target` for every vertex of `Geometry`.
#[derive(Debug, Clone)]
pub struct SampleNearestSurfaceNode;

impl crate::nodes::traits::sealed::Sealed for SampleNearestSurfaceNode {}
impl GeoNodeOp for SampleNearestSurfaceNode {
    fn name(&self) -> &str {
        "Sample Nearest Surface"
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
            NodeSocket::field("Sampled Normal"),
            NodeSocket::field("Sampled Position"),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(src) = inputs.first().and_then(|v| v.as_geometry()) else {
            return Ok(vec![
                SocketValue::Field(AttributeContainer {
                    name: "sampled_normal".into(),
                    domain: AttributeDomain::Point,
                    data: AttributeData::Vector3(Vec::new()),
                }),
                SocketValue::Field(AttributeContainer {
                    name: "sampled_position".into(),
                    domain: AttributeDomain::Point,
                    data: AttributeData::Vector3(Vec::new()),
                }),
            ]);
        };
        let target = inputs.get(1).and_then(|v| v.as_geometry()).unwrap_or(src);
        let bvh = MeshBvh::build(target);
        let mut normals = Vec::with_capacity(src.vertices.len());
        let mut positions = Vec::with_capacity(src.vertices.len());
        for (_, v) in &src.vertices {
            if let Some((pt, n, _)) = bvh.closest_point_local(v.position) {
                normals.push(n);
                positions.push(pt);
            } else {
                normals.push(Vec3::Y);
                positions.push(v.position);
            }
        }
        Ok(vec![
            SocketValue::Field(AttributeContainer {
                name: "sampled_normal".into(),
                domain: AttributeDomain::Point,
                data: AttributeData::Vector3(normals),
            }),
            SocketValue::Field(AttributeContainer {
                name: "sampled_position".into(),
                domain: AttributeDomain::Point,
                data: AttributeData::Vector3(positions),
            }),
        ])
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
    fn test_shortest_edge_paths_when_cube_should_compute_zero_at_root() {
        let cube = Primitives::create_cube(2.0);
        let out = ShortestEdgePathsNode
            .execute(&[SocketValue::Geometry(Some(cube)), SocketValue::Int(0)])
            .expect("shortest paths execute");
        let costs = match &out[0] {
            SocketValue::Field(attr) => match &attr.data {
                AttributeData::Float(v) => v,
                _ => panic!("expected Float"),
            },
            _ => panic!("expected Field"),
        };
        assert_eq!(costs[0], 0.0);
        assert!(costs.iter().skip(1).any(|&c| c >= 1.9));
    }

    #[test]
    fn test_sample_nearest_surface_when_cube_should_return_valid_normals() {
        let cube = Primitives::create_cube(2.0);
        let out = SampleNearestSurfaceNode
            .execute(&[SocketValue::Geometry(Some(cube.clone())), SocketValue::Geometry(Some(cube))])
            .expect("sample nearest execute");
        let normals = match &out[0] {
            SocketValue::Field(attr) => match &attr.data {
                AttributeData::Vector3(v) => v,
                _ => panic!("expected Vector3"),
            },
            _ => panic!("expected Field"),
        };
        assert!(!normals.is_empty());
        assert!(normals.iter().all(|n| n.length() > 0.9));
    }
}
