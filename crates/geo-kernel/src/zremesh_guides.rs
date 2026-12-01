//! ZRemesh Guides (v2.25.0).
//!
//! Guide curves drawn on the mesh surface that direct the auto-remesher
//! (QuadriFlow / DynaMesh) to follow specific topology flow. Guides work by
//! biasing the cross-field used during remeshing: edges near a guide curve
//! are reoriented to be parallel or perpendicular to it.
//!
//! # Data model
//! A `GuideNetwork` holds a list of `GuideStroke` objects, each a polyline of
//! 3D points snapped to the mesh surface. When applied, the network writes a
//! `crease_weight` on edges that cross guide curves, letting QuadriFlow's
//! cross-field solver honour them as alignment constraints.
//!
//! # Operations
//! - `add_stroke` / `remove_stroke` / `clear` — edit the guide network.
//! - `apply_to_mesh` — write crease weights / seam flags to edges near guides.
//! - `snap_to_surface` — project guide points onto the nearest mesh surface.
//! - `visualise_as_mesh` — return a thin-tube Mesh for HUD preview.

use core_math::Vec3;

use crate::mesh::Mesh;

// ─── Guide data ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct GuideStroke {
    /// World-space polyline points on the mesh surface.
    pub points: Vec<Vec3>,
    /// Guide mode: parallel (flow) or perpendicular (cut) to the stroke.
    pub mode: GuideMode,
    /// Crease weight [0,1] written to edges that cross / align with this guide.
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GuideMode {
    /// Edges parallel to the guide get the crease weight (loop flow).
    #[default]
    Flow,
    /// Edges crossing the guide get the crease weight (cut / boundary).
    Cut,
}

impl GuideStroke {
    pub fn new(points: Vec<Vec3>, mode: GuideMode, weight: f32) -> Self {
        Self { points, mode, weight }
    }

    /// Arc length of this stroke.
    pub fn arc_length(&self) -> f32 {
        self.points.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    pub fn is_valid(&self) -> bool { self.points.len() >= 2 }
}

// ─── Guide network ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct GuideNetwork {
    pub strokes: Vec<GuideStroke>,
    /// Radius within which a mesh edge is considered to be "near" a guide.
    pub influence_radius: f32,
}

impl GuideNetwork {
    pub fn new(influence_radius: f32) -> Self {
        Self { strokes: Vec::new(), influence_radius }
    }

    pub fn add_stroke(&mut self, stroke: GuideStroke) {
        self.strokes.push(stroke);
    }

    pub fn remove_stroke(&mut self, idx: usize) {
        if idx < self.strokes.len() { self.strokes.remove(idx); }
    }

    pub fn clear(&mut self) { self.strokes.clear(); }

    pub fn stroke_count(&self) -> usize { self.strokes.len() }

    /// Apply guide influence to a mesh: write crease weights on affected edges.
    /// Returns the count of edges whose crease weight was updated.
    pub fn apply_to_mesh(&self, mesh: &mut Mesh) -> usize {
        if self.strokes.is_empty() { return 0; }
        let r = self.influence_radius.max(1e-6);
        let mut updated = 0usize;

        for (_ek, edge) in &mut mesh.edges {
            // Find edge midpoint.
            let Some(he) = mesh.half_edges.get(edge.half_edge) else { continue };
            let mid = match (mesh.vertices.get(he.origin), mesh.vertices.get(he.target)) {
                (Some(va), Some(vb)) => (va.position + vb.position) * 0.5,
                _ => continue,
            };
            // Find nearest point on any guide stroke.
            let mut best_dist = f32::MAX;
            let mut best_weight = 0.0_f32;
            for stroke in &self.strokes {
                if !stroke.is_valid() { continue; }
                let (d, _t) = nearest_point_on_polyline(&stroke.points, mid);
                if d < best_dist {
                    best_dist = d;
                    best_weight = stroke.weight;
                }
            }
            if best_dist < r {
                // Blend crease weight toward guide weight, falloff by distance.
                let falloff = (1.0 - best_dist / r).clamp(0.0, 1.0);
                let target = best_weight * falloff;
                if target > edge.crease_weight {
                    edge.crease_weight = target;
                    updated += 1;
                }
            }
        }
        updated
    }

    /// Project all guide stroke points onto the nearest mesh surface via raycast
    /// from each point along +Y and -Y, keeping the closer hit.
    pub fn snap_to_surface(&mut self, mesh: &Mesh) {
        for stroke in &mut self.strokes {
            for p in &mut stroke.points {
                if let Some(snapped) = project_point_to_surface(mesh, *p) {
                    *p = snapped;
                }
            }
        }
    }

    /// Generate a preview mesh: thin tube quad ribbons along each guide stroke.
    pub fn visualise_as_mesh(&self, tube_radius: f32) -> Mesh {
        let mut result = Mesh::new();
        for stroke in &self.strokes {
            if !stroke.is_valid() { continue; }
            append_tube(&mut result, &stroke.points, tube_radius);
        }
        result.update_normals();
        result
    }

    /// Total arc length of all strokes combined.
    pub fn total_arc_length(&self) -> f32 {
        self.strokes.iter().map(|s| s.arc_length()).sum()
    }
}

// ─── Internal helpers ─────────────────────────────────────────────────────────

/// Return (distance, t∈[0,1]) from point `p` to the nearest point on a polyline.
fn nearest_point_on_polyline(pts: &[Vec3], p: Vec3) -> (f32, f32) {
    let total_len: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let mut best_dist = f32::MAX;
    let mut best_t = 0.0_f32;
    let mut acc = 0.0_f32;
    for w in pts.windows(2) {
        let seg_len = (w[1] - w[0]).length();
        let dir = if seg_len > 1e-9 { (w[1] - w[0]) / seg_len } else { Vec3::X };
        let proj = (p - w[0]).dot(dir).clamp(0.0, seg_len);
        let closest = w[0] + dir * proj;
        let d = (p - closest).length();
        if d < best_dist {
            best_dist = d;
            best_t = if total_len > 1e-9 { (acc + proj) / total_len } else { 0.0 };
        }
        acc += seg_len;
    }
    (best_dist, best_t)
}

/// Project point `p` to the nearest triangle on the mesh (brute-force).
fn project_point_to_surface(mesh: &Mesh, p: Vec3) -> Option<Vec3> {
    let mut best_dist = f32::MAX;
    let mut best_pos = p;
    for fk in mesh.faces.keys() {
        let face = mesh.faces.get(fk)?;
        let mut verts = Vec::new();
        let mut hek = face.half_edge;
        for _ in 0..32 {
            let he = mesh.half_edges.get(hek)?;
            if let Some(v) = mesh.vertices.get(he.origin) { verts.push(v.position); }
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        if verts.len() < 3 { continue; }
        let closest = closest_point_on_triangle(verts[0], verts[1], verts[2], p);
        let d = (p - closest).length();
        if d < best_dist { best_dist = d; best_pos = closest; }
    }
    if best_dist < f32::MAX { Some(best_pos) } else { None }
}

fn closest_point_on_triangle(a: Vec3, b: Vec3, c: Vec3, p: Vec3) -> Vec3 {
    let ab = b - a; let ac = c - a; let ap = p - a;
    let d1 = ab.dot(ap); let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b; let d3 = ab.dot(bp); let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let cp = p - c; let d5 = ab.dot(cp); let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let denom = (d4 - d3) + (d5 - d6);
        return b + (c - b) * ((d4 - d3) / denom);
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// Append a simple flat-ribbon tube along a polyline to `mesh`.
fn append_tube(mesh: &mut Mesh, pts: &[Vec3], r: f32) {
    let world_up = Vec3::Y;
    let mut prev_left = None;
    let mut prev_right = None;
    for (i, &p) in pts.iter().enumerate() {
        let dir = if i + 1 < pts.len() {
            let d = pts[i + 1] - p;
            let l = d.length();
            if l > 1e-9 { d / l } else { world_up }
        } else if i > 0 {
            let d = p - pts[i - 1];
            let l = d.length();
            if l > 1e-9 { d / l } else { world_up }
        } else { world_up };
        let right = {
            let r2 = dir.cross(world_up);
            let l = r2.length();
            if l > 1e-9 { r2 / l } else { Vec3::X }
        };
        let left_vk = mesh.add_vertex(p - right * r);
        let right_vk = mesh.add_vertex(p + right * r);
        if let (Some(pl), Some(pr)) = (prev_left, prev_right) {
            let _ = mesh.add_face(&[pl, pr, right_vk, left_vk]);
        }
        prev_left = Some(left_vk);
        prev_right = Some(right_vk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_guide_network_apply_marks_edges() {
        let mut mesh = Primitives::create_cube(1.0);
        let mut net = GuideNetwork::new(1.5);
        let stroke = GuideStroke::new(
            vec![Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)],
            GuideMode::Flow, 1.0,
        );
        net.add_stroke(stroke);
        let marked = net.apply_to_mesh(&mut mesh);
        assert!(marked > 0, "guide should influence at least one edge");
    }

    #[test]
    fn test_snap_to_surface_moves_points_closer() {
        let mesh = Primitives::create_uv_sphere(1.0, 8, 8);
        let mut net = GuideNetwork::new(0.5);
        let stroke = GuideStroke::new(
            vec![Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.5, 2.0, 0.0)],
            GuideMode::Cut, 0.8,
        );
        net.add_stroke(stroke);
        net.snap_to_surface(&mesh);
        // After snap, points should be closer to the sphere surface (radius ≈ 1.0).
        for p in &net.strokes[0].points {
            let dist_to_centre = p.length();
            assert!((dist_to_centre - 1.0).abs() < 0.3,
                "snapped point should be near sphere surface, dist={dist_to_centre}");
        }
    }

    #[test]
    fn test_visualise_produces_quads() {
        let mut net = GuideNetwork::new(0.5);
        let stroke = GuideStroke::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::X * 2.0],
            GuideMode::Flow, 1.0,
        );
        net.add_stroke(stroke);
        let preview = net.visualise_as_mesh(0.05);
        assert!(preview.faces.len() > 0, "visualisation should produce quads");
    }

    #[test]
    fn test_arc_length_correct() {
        let stroke = GuideStroke::new(
            vec![Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.0)],
            GuideMode::Flow, 1.0,
        );
        assert!((stroke.arc_length() - 2.0).abs() < 1e-5,
            "arc length of L-shape should be 2.0, got {}", stroke.arc_length());
    }
}
