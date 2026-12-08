//! Edge Flow Tools (v2.27.0).
//!
//! Loop-level editing operations that reposition edge loop vertices:
//! - **Even Space**: redistribute loop vertices to equal arc-length spacing.
//! - **Straighten**: project loop vertices onto the straight line between the
//!   two endpoints of the loop.
//! - **Relax Flow**: smooth loop vertex positions toward surrounding topology,
//!   reducing irregular spacing while preserving overall curvature.
//! - **Slide**: move an edge loop along adjacent edge directions by a factor t.
//!
//! All operations collect the loop first (immutable pass), then apply
//! positional changes (mutable pass) to avoid borrow conflicts.

use core_math::Vec3;

use crate::mesh::{HalfEdgeKey, Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct EdgeFlowSettings {
    /// Blend factor [0,1]: 0 = no change, 1 = full operation.
    pub strength: f32,
    /// For Relax: number of smoothing iterations.
    pub relax_iterations: u32,
}

impl Default for EdgeFlowSettings {
    fn default() -> Self { Self { strength: 1.0, relax_iterations: 3 } }
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Even-space: redistribute the vertices of an edge loop to equal spacing.
    /// `start_he` is any half-edge whose origin starts the loop. Returns the
    /// count of repositioned vertices.
    pub fn even_space_loop(&mut self, start_he: HalfEdgeKey, settings: &EdgeFlowSettings) -> usize {
        let loop_vks = collect_edge_loop(self, start_he);
        if loop_vks.len() < 3 { return 0; }
        let positions: Vec<Vec3> = loop_vks.iter()
            .filter_map(|&vk| self.vertices.get(vk).map(|v| v.position))
            .collect();
        if positions.len() < 3 { return 0; }

        // Compute arc-length parameterisation.
        let mut arc: Vec<f32> = vec![0.0; positions.len()];
        for i in 1..positions.len() {
            arc[i] = arc[i - 1] + (positions[i] - positions[i - 1]).length();
        }
        let Some(&total) = arc.last() else {
            return 0;
        };
        if total < 1e-9 { return 0; }

        let count = positions.len();
        for (i, &vk) in loop_vks.iter().enumerate() {
            if i == 0 || i == count - 1 { continue; }
            let t = i as f32 / (count - 1) as f32;
            let target_arc = t * total;
            let new_pos = sample_arc(&positions, &arc, target_arc);
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = v.position + (new_pos - v.position) * settings.strength;
            }
        }
        self.update_normals();
        count - 2
    }

    /// Straighten: project interior loop vertices onto the line from first to last.
    pub fn straighten_loop(&mut self, start_he: HalfEdgeKey, settings: &EdgeFlowSettings) -> usize {
        let loop_vks = collect_edge_loop(self, start_he);
        if loop_vks.len() < 3 { return 0; }
        let positions: Vec<Vec3> = loop_vks.iter()
            .filter_map(|&vk| self.vertices.get(vk).map(|v| v.position))
            .collect();

        let (Some(&first), Some(&last)) = (positions.first(), positions.last()) else {
            return 0;
        };
        let line_dir = last - first;
        let line_len = line_dir.length();
        if line_len < 1e-9 { return 0; }
        let line_unit = line_dir / line_len;

        let count = positions.len();
        for (i, &vk) in loop_vks.iter().enumerate() {
            if i == 0 || i == count - 1 { continue; }
            let t = i as f32 / (count - 1) as f32;
            let target = first + line_unit * (t * line_len);
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position = v.position + (target - v.position) * settings.strength;
            }
        }
        self.update_normals();
        count - 2
    }

    /// Relax flow: smooth interior loop vertex positions toward their neighbours.
    pub fn relax_loop(&mut self, start_he: HalfEdgeKey, settings: &EdgeFlowSettings) -> usize {
        let loop_vks = collect_edge_loop(self, start_he);
        if loop_vks.len() < 3 { return 0; }
        let count = loop_vks.len();

        for _ in 0..settings.relax_iterations {
            let positions: Vec<Vec3> = loop_vks.iter()
                .filter_map(|&vk| self.vertices.get(vk).map(|v| v.position))
                .collect();
            for i in 1..count.saturating_sub(1) {
                let mid = (positions[i - 1] + positions[i + 1]) * 0.5;
                if let Some(v) = self.vertices.get_mut(loop_vks[i]) {
                    v.position = v.position + (mid - v.position) * settings.strength;
                }
            }
        }
        self.update_normals();
        count - 2
    }

    /// Slide: move edge loop vertices along adjacent edge directions by factor `t` [-1,1].
    /// Positive t slides toward the "next" adjacent loop, negative toward the "previous".
    pub fn slide_loop(
        &mut self, start_he: HalfEdgeKey, t: f32, settings: &EdgeFlowSettings,
    ) -> usize {
        if t.abs() < 1e-9 { return 0; }
        let loop_hes = collect_edge_loop_halfedges(self, start_he);
        if loop_hes.is_empty() { return 0; }

        // For each loop half-edge, find the slide direction via adjacent half-edges.
        let mut deltas: Vec<(VertexKey, Vec3)> = Vec::new();
        for &hek in &loop_hes {
            let (origin, slide_dir) = {
                let Some(he) = self.half_edges.get(hek) else { continue };
                let vk = he.origin;
                let Some(v) = self.vertices.get(vk) else { continue };
                let pos = v.position;

                // Adjacent direction: follow next of twin.
                let twin = he.twin;
                let adj_pos = if let Some(twin_he) = self.half_edges.get(twin) {
                    let next_hek = twin_he.next;
                    if let Some(next_he) = self.half_edges.get(next_hek) {
                        self.vertices.get(next_he.target).map(|v2| v2.position)
                    } else { None }
                } else { None };

                let slide = if let Some(adj) = adj_pos {
                    let d = adj - pos;
                    let l = d.length();
                    if l > 1e-9 { d / l } else { Vec3::ZERO }
                } else { Vec3::ZERO };
                (vk, slide)
            };
            deltas.push((origin, slide_dir * t * settings.strength));
        }

        for (vk, delta) in deltas {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += delta;
            }
        }
        self.update_normals();
        loop_hes.len()
    }

    /// Slides a single vertex along the incident edge best aligned with `direction`
    /// (`clamp` keeps the slide within `[0.0, 0.98]`).
    #[must_use = "handle or propagate the result"]
    pub fn slide_vertex(
        &mut self,
        vk: VertexKey,
        direction: Vec3,
        factor: f32,
        clamp: bool,
    ) -> Result<Vec3, crate::mesh::MeshError> {
        let origin_pos = self
            .vertices
            .get(vk)
            .map(|v| v.position)
            .ok_or_else(|| crate::mesh::MeshError::InvariantFailed("Vertex not found".into()))?;

        let mut neighbors = Vec::new();
        for he in self.half_edges.values() {
            if he.origin == vk {
                neighbors.push(he.target);
            }
        }
        if neighbors.is_empty() {
            return Ok(origin_pos);
        }

        let dir_norm = direction.normalize_or_zero();
        let mut best_target = origin_pos;
        let mut best_dot = f32::NEG_INFINITY;
        for nbr_vk in neighbors {
            if let Some(nbr) = self.vertices.get(nbr_vk) {
                let edge_vec = nbr.position - origin_pos;
                let dot = if dir_norm.length_squared() > 1e-6 {
                    edge_vec.normalize_or_zero().dot(dir_norm)
                } else {
                    1.0
                };
                if dot > best_dot {
                    best_dot = dot;
                    best_target = nbr.position;
                }
            }
        }

        let t = if clamp { factor.clamp(0.0, 0.98) } else { factor };
        let new_pos = origin_pos + (best_target - origin_pos) * t;
        if let Some(v) = self.vertices.get_mut(vk) {
            v.position = new_pos;
        }
        self.update_normals();
        Ok(new_pos)
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn collect_edge_loop(mesh: &Mesh, start: HalfEdgeKey) -> Vec<VertexKey> {
    let hes = collect_edge_loop_halfedges(mesh, start);
    let mut vks: Vec<VertexKey> = hes.iter()
        .filter_map(|&h| mesh.half_edges.get(h).map(|he| he.origin))
        .collect();
    // Append the target of the last half-edge for a full open chain.
    if let Some(&last_hek) = hes.last() {
        if let Some(last_he) = mesh.half_edges.get(last_hek) {
            vks.push(last_he.target);
        }
    }
    vks
}

fn collect_edge_loop_halfedges(mesh: &Mesh, start: HalfEdgeKey) -> Vec<HalfEdgeKey> {
    let mut result = vec![start];
    let mut current = start;
    for _ in 0..1024 {
        // Loop advance: twin → next → (pick the half-edge that continues the loop).
        let Some(he) = mesh.half_edges.get(current) else { break };
        let twin = he.twin;
        let Some(twin_he) = mesh.half_edges.get(twin) else { break };
        // Skip two edges: next.next of twin continues the loop across a quad face.
        let next1 = twin_he.next;
        let Some(he_next1) = mesh.half_edges.get(next1) else { break };
        let next2 = he_next1.next;
        if next2 == start || next2 == current { break; }
        // Check we haven't looped back.
        let Some(he_next2) = mesh.half_edges.get(next2) else { break };
        if he_next2.origin == mesh.half_edges.get(start).map_or(VertexKey::default(), |h| h.origin) {
            break;
        }
        result.push(next2);
        current = next2;
        if result.len() > 512 { break; }
    }
    result
}

fn sample_arc(positions: &[Vec3], arc: &[f32], t: f32) -> Vec3 {
    let Some(&total) = arc.last() else {
        return positions.first().copied().unwrap_or(Vec3::ZERO);
    };
    let t = t.clamp(0.0, total);
    for i in 1..arc.len() {
        if arc[i] >= t {
            let seg_t = if (arc[i] - arc[i - 1]).abs() > 1e-9 {
                (t - arc[i - 1]) / (arc[i] - arc[i - 1])
            } else { 0.0 };
            return positions[i - 1] + (positions[i] - positions[i - 1]) * seg_t;
        }
    }
    *positions.last().unwrap_or(&Vec3::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    fn first_he(mesh: &Mesh) -> HalfEdgeKey {
        mesh.half_edges.keys().next().unwrap()
    }

    #[test]
    fn test_even_space_loop_completes() {
        let mut mesh = Primitives::create_plane(1.0, 1.0, 4, 4);
        mesh.update_normals();
        let hek = first_he(&mesh);
        let settings = EdgeFlowSettings::default();
        let moved = mesh.even_space_loop(hek, &settings);
        assert!(moved <= mesh.vertices.len(), "moved count must be within vertex count");
    }

    #[test]
    fn test_straighten_loop_no_panic() {
        let mut mesh = Primitives::create_plane(1.0, 1.0, 4, 4);
        mesh.update_normals();
        let hek = first_he(&mesh);
        let settings = EdgeFlowSettings::default();
        let _ = mesh.straighten_loop(hek, &settings);
    }

    #[test]
    fn test_relax_loop_no_panic() {
        let mut mesh = Primitives::create_plane(1.0, 1.0, 4, 4);
        mesh.update_normals();
        let hek = first_he(&mesh);
        let settings = EdgeFlowSettings { relax_iterations: 5, ..Default::default() };
        let _ = mesh.relax_loop(hek, &settings);
    }

    #[test]
    fn test_slide_loop_no_panic() {
        let mut mesh = Primitives::create_plane(1.0, 1.0, 4, 4);
        mesh.update_normals();
        let hek = first_he(&mesh);
        let settings = EdgeFlowSettings::default();
        let _ = mesh.slide_loop(hek, 0.3, &settings);
    }

    #[test]
    fn test_sample_arc_endpoints() {
        let pts = vec![Vec3::ZERO, Vec3::X, Vec3::X * 2.0];
        let arc = vec![0.0, 1.0, 2.0];
        let start = sample_arc(&pts, &arc, 0.0);
        let end = sample_arc(&pts, &arc, 2.0);
        assert!(start.length() < 1e-5, "arc at t=0 should be ZERO");
        assert!((end - Vec3::X * 2.0).length() < 1e-5, "arc at t=total should be end");
    }

    #[test]
    fn test_slide_vertex_when_valid_direction_should_move_along_incident_edge() {
        let mut cube = Primitives::create_cube(2.0);
        let vk = cube.vertices.keys().next().expect("cube has vertices");
        let start = cube.vertices[vk].position;
        let new_pos = cube
            .slide_vertex(vk, Vec3::X, 0.5, true)
            .expect("slide_vertex should succeed");
        assert!((new_pos - start).length() > 0.1);
    }
}
