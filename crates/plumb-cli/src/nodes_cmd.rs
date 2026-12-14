//! Headless `GeoNodeGraph` JSON evaluation (`plumb-cli nodes <graph.json> --out <out.glb>`).

use geo_kernel::Mesh;
use geo_nodes::{
    BooleanNode, CubeNode, CylinderNode, ExtrudeNode, GeoNodeGraph, GroupOutputNode, NodeKey,
    SphereNode, SubdivideNode,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphSpec {
    nodes: Vec<NodeSpec>,
    edges: Vec<EdgeSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeSpec {
    id: String,
    kind: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EdgeSpec {
    from: String,
    from_socket: usize,
    to: String,
    to_socket: usize,
}

/// Parses a declarative JSON `GeoNodeGraph` spec and evaluates it headlessly to a `Mesh`.
pub fn evaluate_nodes_json(json_str: &str) -> Result<Mesh, String> {
    let spec: GraphSpec =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid graph JSON: {e}"))?;
    let mut graph = GeoNodeGraph::new();
    let default_keys: Vec<_> = graph.nodes.keys().collect();
    for k in default_keys {
        graph.remove_node(k);
    }

    let mut id_map: std::collections::HashMap<String, NodeKey> = std::collections::HashMap::new();
    for (idx, n) in spec.nodes.iter().enumerate() {
        let pos = [idx as f32 * 180.0, 0.0];
        let key = match n.kind.to_ascii_lowercase().as_str() {
            "cube" => graph.add_node(Box::new(CubeNode), pos),
            "sphere" => graph.add_node(Box::new(SphereNode), pos),
            "cylinder" => graph.add_node(Box::new(CylinderNode), pos),
            "extrude" => graph.add_node(Box::new(ExtrudeNode), pos),
            "subdivide" => graph.add_node(Box::new(SubdivideNode), pos),
            "boolean" => graph.add_node(Box::new(BooleanNode), pos),
            "output" => {
                let k = graph.add_node(Box::new(GroupOutputNode), pos);
                graph.output_node = Some(k);
                k
            }
            other => return Err(format!("Unsupported node kind in JSON graph: {other}")),
        };
        id_map.insert(n.id.clone(), key);
    }

    for e in &spec.edges {
        let from_id = *id_map
            .get(&e.from)
            .ok_or_else(|| format!("Unknown source node '{}'", e.from))?;
        let to_id = *id_map
            .get(&e.to)
            .ok_or_else(|| format!("Unknown target node '{}'", e.to))?;
        graph
            .link(from_id, e.from_socket, to_id, e.to_socket)
            .map_err(|err| format!("Connect error: {err:?}"))?;
    }

    graph
        .evaluate()
        .map_err(|e| format!("Node graph evaluation failed: {e:?}"))?
        .ok_or_else(|| "Node graph produced no output mesh (ensure an 'output' node exists)".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_nodes_json_should_produce_subdivided_cube() {
        let json = r#"{
            "nodes": [
                { "id": "c1", "kind": "cube" },
                { "id": "s1", "kind": "subdivide" },
                { "id": "out", "kind": "output" }
            ],
            "edges": [
                { "from": "c1", "from_socket": 0, "to": "s1", "to_socket": 0 },
                { "from": "s1", "from_socket": 0, "to": "out", "to_socket": 0 }
            ]
        }"#;
        let mesh = evaluate_nodes_json(json);
        assert!(mesh.is_ok());
        assert_eq!(mesh.unwrap_or_else(|_| Mesh::new()).face_count(), 24);
    }
}
