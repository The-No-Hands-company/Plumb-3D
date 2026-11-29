use super::builder::{MeshletBuilder, MeshletConfig};
use super::dag_types::{MeshletDag, MeshletDagLevel, MeshletDagNode};
use crate::mesh::Mesh;
use core_math::Vec3;
use std::collections::{HashMap, HashSet};

/// Configuration parameters for hierarchical DAG generation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletDagConfig {
    /// Configuration for leaf meshlet partitioning
    pub meshlet_config: MeshletConfig,
    /// Maximum number of hierarchical LOD levels to generate (default: 5)
    pub max_levels: usize,
    /// Target cluster group size during hierarchical reduction (typically 2 to 4)
    pub group_size: usize,
}

impl Default for MeshletDagConfig {
    fn default() -> Self {
        Self {
            meshlet_config: MeshletConfig::default(),
            max_levels: 5,
            group_size: 4,
        }
    }
}

/// Builder that generates a Hierarchical Meshlet Directed Acyclic Graph (DAG) for continuous LOD
pub struct MeshletDagBuilder;

impl MeshletDagBuilder {
    /// Builds a `MeshletDag` directly from a 2-manifold BMesh
    pub fn build_from_mesh(mesh: &Mesh, config: MeshletDagConfig) -> MeshletDag {
        let (positions, triangles) = MeshletBuilder::extract_triangles(mesh);
        Self::build_from_triangles(&positions, &triangles, config)
    }

    /// Builds a `MeshletDag` from raw flat vertex positions and indexed triangle indices
    pub fn build_from_triangles(
        positions: &[Vec3],
        triangles: &[[u32; 3]],
        config: MeshletDagConfig,
    ) -> MeshletDag {
        if positions.is_empty() || triangles.is_empty() {
            return MeshletDag::new();
        }

        // 1. Build initial Level 0 leaf clusters
        let base_cluster_mesh =
            MeshletBuilder::build_from_triangles(positions, triangles, config.meshlet_config);
        if base_cluster_mesh.meshlets.is_empty() {
            return MeshletDag::new();
        }

        let mut dag = MeshletDag::new();
        dag.base_triangles = triangles.len();
        dag.base_vertices = positions.len();
        dag.positions = positions.to_vec();

        let mut level0_ids = Vec::with_capacity(base_cluster_mesh.meshlets.len());
        for (i, m) in base_cluster_mesh.meshlets.into_iter().enumerate() {
            let id = i as u32;
            let bs = m.bounding_sphere;
            let node = MeshletDagNode {
                id,
                level: 0,
                meshlet: m,
                children: Vec::new(),
                parents: Vec::new(),
                cluster_error: 0.0,
                parent_error: f32::INFINITY,
                bounding_sphere: bs,
                parent_bounding_sphere: bs,
            };
            dag.nodes.push(node);
            level0_ids.push(id);
        }

        dag.leaf_nodes = level0_ids.clone();
        dag.levels.push(MeshletDagLevel {
            level: 0,
            node_ids: level0_ids,
        });

        // 2. Iteratively build coarser levels until max_levels is reached or 1 cluster remains
        let mut current_level_idx = 0;

        while current_level_idx + 1 < config.max_levels {
            let current_node_ids = dag.levels[current_level_idx].node_ids.clone();
            if current_node_ids.len() <= 1 {
                break;
            }

            let next_level_idx = current_level_idx + 1;
            let new_node_ids = Self::build_coarser_level(
                &mut dag,
                positions,
                &current_node_ids,
                next_level_idx,
                config,
            );

            if new_node_ids.is_empty() {
                break;
            }

            dag.levels.push(MeshletDagLevel {
                level: next_level_idx,
                node_ids: new_node_ids,
            });

            current_level_idx = next_level_idx;
        }

        // 3. Compute parent error and parent bounding spheres across all nodes
        Self::finalize_parent_references(&mut dag);

        dag
    }

    /// Builds a single coarser level L+1 from clusters at level L
    fn build_coarser_level(
        dag: &mut MeshletDag,
        positions: &[Vec3],
        current_node_ids: &[u32],
        next_level: usize,
        config: MeshletDagConfig,
    ) -> Vec<u32> {
        // Group adjacent clusters
        let groups = Self::group_adjacent_clusters(dag, current_node_ids, config.group_size);
        let mut new_node_ids = Vec::new();

        for group in groups {
            if group.is_empty() {
                continue;
            }

            // Extract all triangles and vertices in this group
            let mut group_triangles = Vec::new();
            let mut group_vertex_set = HashSet::new();

            for &child_id in &group {
                let child = &dag.nodes[child_id as usize];
                for t in &child.meshlet.triangles {
                    let g0 = child.meshlet.vertices[t[0] as usize];
                    let g1 = child.meshlet.vertices[t[1] as usize];
                    let g2 = child.meshlet.vertices[t[2] as usize];
                    group_triangles.push([g0, g1, g2]);
                    group_vertex_set.insert(g0);
                    group_vertex_set.insert(g1);
                    group_vertex_set.insert(g2);
                }
            }

            // Identify external boundary vertices (vertices shared with clusters outside this group)
            let mut boundary_vertices = HashSet::new();
            let group_set: HashSet<u32> = group.iter().copied().collect();

            for &other_id in current_node_ids {
                if !group_set.contains(&other_id) {
                    let other = &dag.nodes[other_id as usize];
                    for &ov in &other.meshlet.vertices {
                        if group_vertex_set.contains(&ov) {
                            boundary_vertices.insert(ov);
                        }
                    }
                }
            }

            // Simplify internal geometry of the group while locking external boundary vertices
            let (simplified_triangles, step_error) =
                Self::simplify_group(&group_triangles, positions, &boundary_vertices);

            // Inherit maximum child error plus step error
            let max_child_error = group
                .iter()
                .map(|&cid| dag.nodes[cid as usize].cluster_error)
                .fold(0.0f32, f32::max);
            let combined_error = max_child_error + step_error;

            // Partition simplified triangles into new parent meshlets
            let parent_cluster_mesh = MeshletBuilder::build_from_triangles(
                positions,
                &simplified_triangles,
                config.meshlet_config,
            );

            // Compute parent bounding sphere enclosing all group children
            let parent_sphere = Self::compute_group_bounding_sphere(dag, &group);

            for parent_meshlet in parent_cluster_mesh.meshlets {
                let new_id = dag.nodes.len() as u32;
                let bs = parent_meshlet.bounding_sphere;
                let parent_node = MeshletDagNode {
                    id: new_id,
                    level: next_level,
                    meshlet: parent_meshlet,
                    children: group.clone(),
                    parents: Vec::new(),
                    cluster_error: combined_error,
                    parent_error: f32::INFINITY,
                    bounding_sphere: bs,
                    parent_bounding_sphere: parent_sphere,
                };

                // Link child -> parent
                for &child_id in &group {
                    dag.nodes[child_id as usize].parents.push(new_id);
                }

                dag.nodes.push(parent_node);
                new_node_ids.push(new_id);
            }
        }

        new_node_ids
    }

    /// Partitions cluster IDs at the current level into adjacent groups of size ~group_size
    fn group_adjacent_clusters(
        dag: &MeshletDag,
        node_ids: &[u32],
        group_size: usize,
    ) -> Vec<Vec<u32>> {
        let mut vertex_to_nodes: HashMap<u32, Vec<u32>> = HashMap::new();
        for &nid in node_ids {
            let node = &dag.nodes[nid as usize];
            for &v in &node.meshlet.vertices {
                vertex_to_nodes.entry(v).or_default().push(nid);
            }
        }

        let mut visited = HashSet::new();
        let mut groups = Vec::new();

        for &start_id in node_ids {
            if visited.contains(&start_id) {
                continue;
            }

            let mut group = Vec::new();
            let mut queue = vec![start_id];
            visited.insert(start_id);

            while let Some(current) = queue.pop() {
                group.push(current);
                if group.len() >= group_size {
                    break;
                }

                let current_node = &dag.nodes[current as usize];
                for &v in &current_node.meshlet.vertices {
                    if let Some(neighbors) = vertex_to_nodes.get(&v) {
                        for &nbr in neighbors {
                            if !visited.contains(&nbr) {
                                visited.insert(nbr);
                                queue.push(nbr);
                                if group.len() + queue.len() >= group_size {
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            groups.push(group);
        }

        groups
    }

    /// Simplifies the triangles within a cluster group while preserving locked boundary vertices
    fn simplify_group(
        triangles: &[[u32; 3]],
        positions: &[Vec3],
        locked_vertices: &HashSet<u32>,
    ) -> (Vec<[u32; 3]>, f32) {
        if triangles.len() <= 16 {
            return (triangles.to_vec(), 0.0);
        }

        // Decimate internal edges: collapse internal vertex u to v if u is unlocked
        let mut remap: HashMap<u32, u32> = HashMap::new();
        let mut max_disp = 0.0f32;

        let target_tri_count = (triangles.len() / 2).max(8);
        let mut current_tri_count = triangles.len();

        for t in triangles {
            if current_tri_count <= target_tri_count {
                break;
            }

            let v0 = *remap.get(&t[0]).unwrap_or(&t[0]);
            let v1 = *remap.get(&t[1]).unwrap_or(&t[1]);
            let v2 = *remap.get(&t[2]).unwrap_or(&t[2]);

            if v0 == v1 || v1 == v2 || v2 == v0 {
                continue;
            }

            // Check edge 0-1
            let (u, v) = if !locked_vertices.contains(&v0) {
                (v0, v1)
            } else if !locked_vertices.contains(&v1) {
                (v1, v0)
            } else if !locked_vertices.contains(&v2) {
                (v2, v0)
            } else {
                continue;
            };

            if u != v && !remap.contains_key(&u) {
                let p_u = positions[u as usize];
                let p_v = positions[v as usize];
                let dist = p_u.distance(p_v);
                max_disp = max_disp.max(dist);
                remap.insert(u, v);
                current_tri_count = current_tri_count.saturating_sub(2);
            }
        }

        // Reconstruct simplified triangles removing degenerates
        let mut simplified = Vec::with_capacity(triangles.len());
        for t in triangles {
            let mut v0 = *remap.get(&t[0]).unwrap_or(&t[0]);
            let mut v1 = *remap.get(&t[1]).unwrap_or(&t[1]);
            let mut v2 = *remap.get(&t[2]).unwrap_or(&t[2]);

            // Follow remap chain if any
            while let Some(&next) = remap.get(&v0) {
                if next == v0 {
                    break;
                }
                v0 = next;
            }
            while let Some(&next) = remap.get(&v1) {
                if next == v1 {
                    break;
                }
                v1 = next;
            }
            while let Some(&next) = remap.get(&v2) {
                if next == v2 {
                    break;
                }
                v2 = next;
            }

            if v0 != v1 && v1 != v2 && v2 != v0 {
                simplified.push([v0, v1, v2]);
            }
        }

        if simplified.is_empty() {
            (triangles.to_vec(), 0.0)
        } else {
            (simplified, max_disp)
        }
    }

    /// Computes a bounding sphere enclosing an entire group of nodes
    fn compute_group_bounding_sphere(dag: &MeshletDag, group: &[u32]) -> ([f32; 3], f32) {
        if group.is_empty() {
            return ([0.0, 0.0, 0.0], 0.0);
        }

        let mut min_bound = Vec3::splat(f32::INFINITY);
        let mut max_bound = Vec3::splat(f32::NEG_INFINITY);

        for &nid in group {
            let node = &dag.nodes[nid as usize];
            let c = node.sphere_center();
            let r = node.sphere_radius();
            min_bound = min_bound.min(c - Vec3::splat(r));
            max_bound = max_bound.max(c + Vec3::splat(r));
        }

        let center = (min_bound + max_bound) * 0.5;
        let radius = (max_bound - min_bound).length() * 0.5;
        ([center.x, center.y, center.z], radius)
    }

    /// Finalizes root nodes and computes parent error & parent bounding spheres
    fn finalize_parent_references(dag: &mut MeshletDag) {
        let mut root_ids = Vec::new();
        for i in 0..dag.nodes.len() {
            if dag.nodes[i].parents.is_empty() {
                dag.nodes[i].parent_error = f32::INFINITY;
                root_ids.push(i as u32);
            } else {
                let parent_min_error = dag.nodes[i]
                    .parents
                    .iter()
                    .map(|&pid| dag.nodes[pid as usize].cluster_error)
                    .fold(f32::INFINITY, f32::min);
                dag.nodes[i].parent_error = parent_min_error;
            }
        }
        dag.root_nodes = root_ids;
    }
}
