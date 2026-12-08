use crate::mesh::{Mesh, MeshError, VertexGroup, VertexKey};
use crate::modifiers::{Modifier, SubdivideModifier};
use core_math::{Vec2, Vec3};
use std::collections::HashMap;

/// A spherical control node in a Dust3D-style B-Mesh skeleton graph.
#[derive(Debug, Clone)]
pub struct SkeletonNode {
    pub id: u32,
    pub name: String,
    pub position: Vec3,
    pub radius: f32,
    pub mirror_x: bool,
}

/// A directed bone link connecting two `SkeletonNode` IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkeletonEdge {
    pub from_id: u32,
    pub to_id: u32,
}

/// Output of `SkeletonGraph::generate_mesh`: manifold quad-dominant base mesh + auto-rig weights.
#[derive(Debug, Clone)]
pub struct BMeshResult {
    pub mesh: Mesh,
    pub expanded_nodes: Vec<SkeletonNode>,
    pub expanded_edges: Vec<SkeletonEdge>,
}

/// Dust3D-style Skeleton-to-Base-Mesh graph with per-node radii, X-mirroring, and auto-rigging.
#[derive(Debug, Clone, Default)]
pub struct SkeletonGraph {
    pub nodes: Vec<SkeletonNode>,
    pub edges: Vec<SkeletonEdge>,
    next_id: u32,
}

impl SkeletonGraph {
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            next_id: 1,
        }
    }

    /// Adds a node and returns its unique ID.
    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        position: Vec3,
        radius: f32,
        mirror_x: bool,
    ) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let safe_pos = if position.is_finite() {
            position
        } else {
            Vec3::ZERO
        };
        let safe_r = if radius.is_finite() {
            radius.clamp(0.01, 10.0)
        } else {
            0.1
        };
        self.nodes.push(SkeletonNode {
            id,
            name: name.into(),
            position: safe_pos,
            radius: safe_r,
            mirror_x,
        });
        id
    }

    /// Connects two existing node IDs with a bone edge.
    pub fn connect(&mut self, from_id: u32, to_id: u32) {
        if from_id == to_id {
            return;
        }
        let exists = self
            .edges
            .iter()
            .any(|e| (e.from_id == from_id && e.to_id == to_id) || (e.from_id == to_id && e.to_id == from_id));
        if !exists {
            self.edges.push(SkeletonEdge { from_id, to_id });
        }
    }

    /// Builds a 1.70 m 8-head adult human female A-pose skeleton preset.
    #[must_use]
    pub fn humanoid_female_a_pose() -> Self {
        let mut g = Self::new();
        let pelvis = g.add_node("Pelvis", Vec3::new(0.0, 0.85, 0.0), 0.14, false);
        let waist = g.add_node("Waist", Vec3::new(0.0, 1.06, -0.01), 0.105, false);
        let chest = g.add_node("Chest", Vec3::new(0.0, 1.27, 0.02), 0.135, false);
        let neck_base = g.add_node("NeckBase", Vec3::new(0.0, 1.42, 0.0), 0.06, false);
        let head = g.add_node("Head", Vec3::new(0.0, 1.59, 0.01), 0.095, false);

        g.connect(pelvis, waist);
        g.connect(waist, chest);
        g.connect(chest, neck_base);
        g.connect(neck_base, head);

        // Mirrored Arms (~45° A-pose)
        let shoulder = g.add_node("Shoulder", Vec3::new(0.18, 1.38, -0.01), 0.06, true);
        let elbow = g.add_node("Elbow", Vec3::new(0.37, 1.13, -0.02), 0.045, true);
        let wrist = g.add_node("Wrist", Vec3::new(0.54, 0.88, 0.02), 0.032, true);
        let hand = g.add_node("Hand", Vec3::new(0.62, 0.74, 0.03), 0.04, true);

        g.connect(chest, shoulder);
        g.connect(shoulder, elbow);
        g.connect(elbow, wrist);
        g.connect(wrist, hand);

        // Mirrored Legs
        let hip = g.add_node("Hip", Vec3::new(0.10, 0.82, 0.0), 0.085, true);
        let knee = g.add_node("Knee", Vec3::new(0.10, 0.45, 0.01), 0.055, true);
        let ankle = g.add_node("Ankle", Vec3::new(0.10, 0.08, -0.01), 0.038, true);
        let foot = g.add_node("Foot", Vec3::new(0.10, 0.03, 0.12), 0.045, true);

        g.connect(pelvis, hip);
        g.connect(hip, knee);
        g.connect(knee, ankle);
        g.connect(ankle, foot);

        g
    }

    /// Expands `mirror_x` nodes and edges into a complete symmetric graph.
    #[must_use]
    pub fn expand_mirrored(&self) -> (Vec<SkeletonNode>, Vec<SkeletonEdge>) {
        let mut out_nodes = self.nodes.clone();
        let mut out_edges = self.edges.clone();
        let mut mirror_map: HashMap<u32, u32> = HashMap::new();
        let mut next_mir_id = self
            .nodes
            .iter()
            .map(|n| n.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        for n in &self.nodes {
            if n.mirror_x && n.position.x.abs() > 1e-4 {
                let mid = next_mir_id;
                next_mir_id += 1;
                mirror_map.insert(n.id, mid);
                out_nodes.push(SkeletonNode {
                    id: mid,
                    name: format!("{}_L", n.name),
                    position: Vec3::new(-n.position.x, n.position.y, n.position.z),
                    radius: n.radius,
                    mirror_x: false,
                });
            }
        }

        for e in &self.edges {
            let ma = mirror_map.get(&e.from_id).copied();
            let mb = mirror_map.get(&e.to_id).copied();
            if ma.is_some() || mb.is_some() {
                out_edges.push(SkeletonEdge {
                    from_id: ma.unwrap_or(e.from_id),
                    to_id: mb.unwrap_or(e.to_id),
                });
            }
        }

        (out_nodes, out_edges)
    }

    /// Generates a manifold quad-dominant base mesh with Catmull-Clark smoothing,
    /// auto-UVs, and distance-normalized `VertexGroup` auto-rigging weights.
    #[must_use = "handle or propagate the result"]
    pub fn generate_mesh(&self, subdiv_levels: u32) -> Result<BMeshResult, MeshError> {
        let (exp_nodes, exp_edges) = self.expand_mirrored();
        if exp_nodes.is_empty() || exp_edges.is_empty() {
            return Err(MeshError::InvariantFailed(
                "SkeletonGraph requires at least 2 connected nodes".into(),
            ));
        }

        let node_by_id: HashMap<u32, &SkeletonNode> =
            exp_nodes.iter().map(|n| (n.id, n)).collect();
        let mut adj: HashMap<u32, Vec<u32>> = HashMap::with_capacity(exp_nodes.len());
        for e in &exp_edges {
            if node_by_id.contains_key(&e.from_id) && node_by_id.contains_key(&e.to_id) {
                adj.entry(e.from_id).or_default().push(e.to_id);
                adj.entry(e.to_id).or_default().push(e.from_id);
            }
        }

        let mut mesh = Mesh::new();

        // Build per-bone tapered quad sleeves and stitch contiguous chains
        for e in &exp_edges {
            let (Some(na), Some(nb)) = (node_by_id.get(&e.from_id), node_by_id.get(&e.to_id)) else {
                continue;
            };
            let delta = nb.position - na.position;
            let len = delta.length();
            if len < 1e-5 {
                continue;
            }
            let dir = delta / len;
            let up = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
            let tangent = dir.cross(up).normalize_or_zero();
            let bitangent = dir.cross(tangent).normalize_or_zero();

            let segs = 3usize;
            let mut rings: Vec<[VertexKey; 4]> = Vec::with_capacity(segs + 1);
            for s in 0..=segs {
                let t = s as f32 / segs as f32;
                let center = na.position.lerp(nb.position, t);
                let r = na.radius + (nb.radius - na.radius) * t;
                let v_coord = t;
                let offsets = [
                    tangent * r + bitangent * r,
                    -tangent * r + bitangent * r,
                    -tangent * r - bitangent * r,
                    tangent * r - bitangent * r,
                ];
                let ring = [
                    mesh.add_vertex_with_uv(center + offsets[0], Vec2::new(0.0, v_coord)),
                    mesh.add_vertex_with_uv(center + offsets[1], Vec2::new(0.25, v_coord)),
                    mesh.add_vertex_with_uv(center + offsets[2], Vec2::new(0.5, v_coord)),
                    mesh.add_vertex_with_uv(center + offsets[3], Vec2::new(0.75, v_coord)),
                ];
                rings.push(ring);
            }

            // Side quads
            for s in 0..segs {
                for k in 0..4 {
                    let nk = (k + 1) % 4;
                    let _ = mesh.add_face(&[
                        rings[s][k],
                        rings[s + 1][k],
                        rings[s + 1][nk],
                        rings[s][nk],
                    ]);
                }
            }
            // End caps (closed manifold sleeves before spatial-hash weld)
            let _ = mesh.add_face(&[rings[0][3], rings[0][2], rings[0][1], rings[0][0]]);
            let last = rings[segs];
            let _ = mesh.add_face(&[last[0], last[1], last[2], last[3]]);
        }

        // Add junction spheres at branching hubs (degree >= 3) so joints fill smoothly
        for n in &exp_nodes {
            if adj.get(&n.id).map(|v| v.len()).unwrap_or(0) >= 3 {
                let hub = crate::Primitives::create_box_parametric(
                    n.radius * 1.9,
                    n.radius * 1.9,
                    n.radius * 1.9,
                    1,
                    1,
                    1,
                );
                let mut shifted = hub;
                for v in shifted.vertices.values_mut() {
                    v.position += n.position;
                }
                mesh = crate::loose_parts::merge_meshes(&[mesh, shifted]);
            }
        }

        // Spatial-hash weld overlapping joint corners (O(N))
        let min_r = exp_nodes
            .iter()
            .map(|n| n.radius)
            .fold(0.05_f32, f32::min);
        if let Ok(welded) = mesh.weld_vertices_by_distance((min_r * 0.35).clamp(0.004, 0.03)) {
            mesh = welded;
        }

        // Apply Catmull-Clark Subdivision for smooth organic quad surface
        let levels = subdiv_levels.clamp(0, 3);
        if levels > 0 {
            let sub = SubdivideModifier::new(levels);
            if let Ok(subdivided) = sub.apply(&mesh) {
                mesh = subdivided;
            }
        }

        // Auto-Rig: assign smooth inverse-distance weights to each SkeletonNode VertexGroup
        let mut groups: Vec<VertexGroup> = exp_nodes
            .iter()
            .map(|n| VertexGroup::new(&n.name))
            .collect();

        for (vk, vert) in &mesh.vertices {
            let mut weights = Vec::with_capacity(exp_nodes.len());
            let mut sum = 0.0_f32;
            for (ni, n) in exp_nodes.iter().enumerate() {
                let d = (vert.position - n.position).length();
                let infl = (n.radius * 2.5).max(0.05);
                let w = 1.0 / (0.01 + (d / infl).powi(2));
                if w > 0.02 {
                    weights.push((ni, w));
                    sum += w;
                }
            }
            if sum > 1e-6 {
                for (ni, w) in weights {
                    groups[ni].set_weight(vk, (w / sum).clamp(0.0, 1.0));
                }
            }
        }
        mesh.vertex_groups = groups;
        mesh.update_normals();

        Ok(BMeshResult {
            mesh,
            expanded_nodes: exp_nodes,
            expanded_edges: exp_edges,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_humanoid_female_a_pose_when_generated_should_produce_rigged_quad_mesh() {
        let skel = SkeletonGraph::humanoid_female_a_pose();
        let res = skel.generate_mesh(1).expect("bmesh generate");
        assert!(res.mesh.vertices.len() > 200);
        assert!(res.mesh.faces.len() > 150);
        assert!(!res.mesh.vertex_groups.is_empty());
        assert_eq!(res.mesh.vertex_groups.len(), res.expanded_nodes.len());
    }
}
