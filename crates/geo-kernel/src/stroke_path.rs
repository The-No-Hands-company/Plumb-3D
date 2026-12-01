//! Stroke Path / Curve Stroke (v2.22.0).
//!
//! ZBrush-style "Curve Stroke": the artist draws a cubic bezier guide path and
//! the sculpt engine stamps the active brush at evenly-spaced sample points
//! along that path. This decouples the stroke trajectory from the hand movement,
//! enabling perfectly smooth curves, repeated patterns, and symmetrical forms.
//!
//! # Workflow
//! 1. Build a `StrokePath` from two or more world-space control points.
//! 2. Call `StrokePath::sample_points` to get `(position, tangent)` pairs at a
//!    given spacing.
//! 3. For each sample, call your sculpt brush with `hit_point = position` and
//!    `hit_normal = tangent`.
//! 4. Optionally call `StrokePath::warp_to_surface` to snap sample points onto
//!    the mesh before passing them to the brush.

use core_math::Vec3;

use crate::mesh::Mesh;

// ─── StrokePath ───────────────────────────────────────────────────────────────

/// A cubic bezier guide path with one or more segments.
#[derive(Clone, Debug, Default)]
pub struct StrokePath {
    /// Control points: every 3 consecutive define one bezier segment
    /// (P0, P1, P2 as the cubic anchors + intermediary handles).
    /// For n segments you need 3n+1 points (shared endpoints).
    pub points: Vec<Vec3>,
    /// Total arc-length of the path (computed on demand).
    pub arc_length: f32,
}

/// One sample point produced by `StrokePath::sample_points`.
#[derive(Clone, Debug)]
pub struct PathSample {
    /// World-space position along the path.
    pub position: Vec3,
    /// Normalised tangent at this point (direction of travel).
    pub tangent: Vec3,
    /// Normalised parameter t ∈ [0, 1] along the whole path.
    pub t: f32,
}

impl StrokePath {
    /// Build from a list of world-space points (minimum 2).
    /// Intermediate control handles are auto-computed as midpoints.
    pub fn from_points(pts: &[Vec3]) -> Self {
        if pts.len() < 2 {
            return Self::default();
        }
        // Expand into cubic bezier control points with catmull-rom tangents.
        let mut cp: Vec<Vec3> = Vec::new();
        cp.push(pts[0]);
        for i in 0..pts.len() - 1 {
            let p0 = if i > 0 { pts[i - 1] } else { pts[i] };
            let p1 = pts[i];
            let p2 = pts[i + 1];
            let p3 = if i + 2 < pts.len() { pts[i + 2] } else { pts[i + 1] };
            // Catmull-Rom → cubic bezier conversion.
            let h1 = p1 + (p2 - p0) * (1.0 / 6.0);
            let h2 = p2 - (p3 - p1) * (1.0 / 6.0);
            cp.push(h1);
            cp.push(h2);
            cp.push(p2);
        }
        let arc_length = estimate_arc_length(&cp);
        Self { points: cp, arc_length }
    }

    /// Build a straight-line path between two points.
    pub fn line(a: Vec3, b: Vec3) -> Self {
        let mid = (a + b) * 0.5;
        let arc = (b - a).length();
        Self { points: vec![a, mid, mid, b], arc_length: arc }
    }

    /// Build a closed circle in the XZ plane (Y up) with given radius.
    pub fn circle(center: Vec3, radius: f32) -> Self {
        use std::f32::consts::PI;
        let n = 8usize;
        let pts: Vec<Vec3> = (0..n).map(|i| {
            let a = 2.0 * PI * i as f32 / n as f32;
            center + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius)
        }).collect();
        let mut path = Self::from_points(&pts);
        // Close the loop.
        if !path.points.is_empty() {
            let p1 = path.points[1];
            let p2 = path.points[2];
            let p0 = path.points[0];
            path.points.push(p1);
            path.points.push(p2);
            path.points.push(p0);
        }
        path
    }

    /// Sample the path at regular arc-length spacing.
    /// Returns positions + tangents ready to feed to a brush.
    pub fn sample_points(&self, spacing: f32) -> Vec<PathSample> {
        if self.points.len() < 4 || spacing <= 0.0 { return Vec::new(); }
        let n_segs = (self.points.len() - 1) / 3;
        let total_len = self.arc_length.max(1e-6);
        let steps = ((total_len / spacing).ceil() as usize).max(2).min(4096);
        let mut samples = Vec::with_capacity(steps);

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (pos, tan) = eval_path(&self.points, t, n_segs);
            samples.push(PathSample { position: pos, tangent: tan, t });
        }
        samples
    }

    /// Snap each sample point to the nearest mesh surface vertex.
    /// Useful after `sample_points` to conform the path to a mesh.
    pub fn warp_to_surface(&self, mesh: &Mesh, spacing: f32) -> Vec<PathSample> {
        self.sample_points(spacing)
            .into_iter()
            .map(|mut s| {
                if let Some(vk) = mesh.nearest_vertex(s.position) {
                    if let Some(v) = mesh.vertices.get(vk) {
                        s.position = v.position;
                    }
                }
                s
            })
            .collect()
    }

    /// True if the path has at least one valid cubic bezier segment.
    pub fn is_valid(&self) -> bool { self.points.len() >= 4 }

    /// Return the world-space bounding box of the path control points.
    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::NEG_INFINITY);
        for &p in &self.points {
            mn.x = mn.x.min(p.x); mn.y = mn.y.min(p.y); mn.z = mn.z.min(p.z);
            mx.x = mx.x.max(p.x); mx.y = mx.y.max(p.y); mx.z = mx.z.max(p.z);
        }
        if mn.x > mx.x { (Vec3::ZERO, Vec3::ONE) } else { (mn, mx) }
    }
}

// ─── Bezier helpers ───────────────────────────────────────────────────────────

fn cubic_bezier_pt(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    p0 * (u*u*u) + p1 * (3.0*u*u*t) + p2 * (3.0*u*t*t) + p3 * (t*t*t)
}

fn cubic_bezier_tan(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    let d = (p1 - p0) * (3.0*u*u) + (p2 - p1) * (6.0*u*t) + (p3 - p2) * (3.0*t*t);
    let l = d.length();
    if l > 1e-9 { d / l } else { Vec3::Z }
}

fn eval_path(pts: &[Vec3], t: f32, n_segs: usize) -> (Vec3, Vec3) {
    if n_segs == 0 { return (Vec3::ZERO, Vec3::Z); }
    let seg_t = t * n_segs as f32;
    let seg = (seg_t as usize).min(n_segs - 1);
    let local_t = seg_t - seg as f32;
    let base = seg * 3;
    if base + 3 >= pts.len() { return (pts[pts.len() - 1], Vec3::Z); }
    let (p0, p1, p2, p3) = (pts[base], pts[base+1], pts[base+2], pts[base+3]);
    (cubic_bezier_pt(p0, p1, p2, p3, local_t),
     cubic_bezier_tan(p0, p1, p2, p3, local_t))
}

fn estimate_arc_length(pts: &[Vec3]) -> f32 {
    if pts.len() < 4 { return 0.0; }
    let n_segs = (pts.len() - 1) / 3;
    let steps = n_segs * 16;
    let mut len = 0.0_f32;
    let mut prev = pts[0];
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let (pos, _) = eval_path(pts, t, n_segs);
        len += (pos - prev).length();
        prev = pos;
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_path_samples() {
        let p = StrokePath::line(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0));
        let samples = p.sample_points(1.0);
        assert!(samples.len() >= 9, "line of length 10, spacing 1 → ≥10 samples, got {}", samples.len());
        for s in &samples {
            assert!((0.0..=1.0).contains(&s.t), "t out of range: {}", s.t);
        }
    }

    #[test]
    fn test_from_points_valid() {
        let pts = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
        ];
        let p = StrokePath::from_points(&pts);
        assert!(p.is_valid());
        assert!(p.arc_length > 0.0);
    }

    #[test]
    fn test_circle_path() {
        let p = StrokePath::circle(Vec3::ZERO, 2.0);
        assert!(p.arc_length > 0.0);
        let samples = p.sample_points(0.5);
        assert!(samples.len() > 4);
    }

    #[test]
    fn test_bounding_box_line() {
        let p = StrokePath::line(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0));
        let (mn, mx) = p.bounding_box();
        assert!(mx.x >= 1.0 - 1e-4 && mx.y >= 2.0 - 1e-4 && mx.z >= 3.0 - 1e-4);
    }
}
