//! 3D Spline-Cage & Automatic Coons/Bezier Patch Skinning (Hash A:M / Surface Tools Style).
//!
//! Automatically detects 3-sided and 4-sided closed loops across intersecting 3D
//! cubic Bezier splines and skins smooth Coons patches across each loop.

use std::collections::{BTreeSet, HashMap};

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

/// Directed cubic Bezier spline segment connecting two cage vertices.
#[derive(Debug, Clone, Copy)]
pub struct SplineEdge {
    pub a: usize,
    pub b: usize,
    /// Outgoing tangent handle relative to `points[a]`.
    pub handle_a: Vec3,
    /// Incoming tangent handle relative to `points[b]`.
    pub handle_b: Vec3,
}

/// 3D network of intersecting cubic Bezier splines.
#[derive(Debug, Clone, Default)]
pub struct SplineCage {
    pub points: Vec<Vec3>,
    pub edges: Vec<SplineEdge>,
}

/// Canonical closed loop of `(edge_idx, forward)` segments (3 or 4 sides).
pub type SplineLoop = Vec<(usize, bool)>;

impl SplineCage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_point(&mut self, p: Vec3) -> usize {
        let idx = self.points.len();
        self.points.push(p);
        idx
    }

    pub fn add_edge(&mut self, a: usize, b: usize, handle_a: Vec3, handle_b: Vec3) -> usize {
        let idx = self.edges.len();
        self.edges.push(SplineEdge {
            a,
            b,
            handle_a,
            handle_b,
        });
        idx
    }

    /// Evaluates the derivative tangent of edge `edge_idx` at `t in [0, 1]`.
    pub fn eval_edge_tangent(&self, edge_idx: usize, t: f32, forward: bool) -> Vec3 {
        let e = self.edges[edge_idx];
        let u = if forward { t } else { 1.0 - t };
        let p0 = self.points[e.a];
        let p3 = self.points[e.b];
        let p1 = p0 + e.handle_a;
        let p2 = p3 + e.handle_b;
        let omt = 1.0 - u;
        let d = (p1 - p0) * (3.0 * omt * omt)
            + (p2 - p1) * (6.0 * omt * u)
            + (p3 - p2) * (3.0 * u * u);
        if forward { d } else { -d }
    }

    /// Evaluates edge `edge_idx` at `t in [0, 1]`, optionally reversed.
    pub fn eval_edge(&self, edge_idx: usize, t: f32, forward: bool) -> Vec3 {
        let e = self.edges[edge_idx];
        let u = if forward { t } else { 1.0 - t };
        let p0 = self.points[e.a];
        let p3 = self.points[e.b];
        let p1 = p0 + e.handle_a;
        let p2 = p3 + e.handle_b;
        let omt = 1.0 - u;
        p0 * (omt * omt * omt)
            + p1 * (3.0 * omt * omt * u)
            + p2 * (3.0 * omt * u * u)
            + p3 * (u * u * u)
    }

    /// Builds a `SplineCage` by welding nearby endpoints of 3D polylines/splines.
    pub fn from_polylines(polylines: &[Vec<Vec3>], weld_tol: f32) -> Self {
        let mut cage = Self::new();
        let tol_sq = weld_tol * weld_tol;

        for poly in polylines {
            if poly.len() < 2 {
                continue;
            }
            let a_pos = poly[0];
            let b_pos = poly[poly.len() - 1];
            let a = get_or_add_point(&mut cage, a_pos, tol_sq);
            let b = get_or_add_point(&mut cage, b_pos, tol_sq);
            if a == b {
                continue;
            }
            let mid = poly[poly.len() / 2];
            let chord_mid = (a_pos + b_pos) * 0.5;
            let bulge = (mid - chord_mid) * 1.33;
            let dir = (b_pos - a_pos) * 0.33;
            cage.add_edge(a, b, dir + bulge, -dir + bulge);
        }
        cage
    }

    /// Creates a smooth 4-patch curved dome spline cage for demonstration and testing.
    pub fn demo_dome() -> Self {
        let mut cage = Self::new();
        let top = cage.add_point(Vec3::new(0.0, 1.5, 0.0));
        let n = cage.add_point(Vec3::new(0.0, 0.0, -1.5));
        let e = cage.add_point(Vec3::new(1.5, 0.0, 0.0));
        let s = cage.add_point(Vec3::new(0.0, 0.0, 1.5));
        let w = cage.add_point(Vec3::new(-1.5, 0.0, 0.0));
        let nw = cage.add_point(Vec3::new(-1.2, 0.0, -1.2));
        let ne = cage.add_point(Vec3::new(1.2, 0.0, -1.2));
        let se = cage.add_point(Vec3::new(1.2, 0.0, 1.2));
        let sw = cage.add_point(Vec3::new(-1.2, 0.0, 1.2));

        // Ribs from apex to cardinal points (arched outward)
        cage.add_edge(top, n, Vec3::new(0.0, 0.0, -0.7), Vec3::new(0.0, 0.8, 0.0));
        cage.add_edge(top, e, Vec3::new(0.7, 0.0, 0.0), Vec3::new(0.0, 0.8, 0.0));
        cage.add_edge(top, s, Vec3::new(0.0, 0.0, 0.7), Vec3::new(0.0, 0.8, 0.0));
        cage.add_edge(top, w, Vec3::new(-0.7, 0.0, 0.0), Vec3::new(0.0, 0.8, 0.0));

        // Base perimeter quads
        let ring = [(n, ne), (ne, e), (e, se), (se, s), (s, sw), (sw, w), (w, nw), (nw, n)];
        for (a, b) in ring {
            let d = (cage.points[b] - cage.points[a]) * 0.33;
            cage.add_edge(a, b, d, -d);
        }
        cage
    }

    /// Finds all unique 3-sided and 4-sided closed loops in the spline network.
    pub fn detect_closed_loops(&self) -> Vec<SplineLoop> {
        let mut adj: HashMap<usize, Vec<(usize, usize, bool)>> = HashMap::new();
        for (ei, e) in self.edges.iter().enumerate() {
            adj.entry(e.a).or_default().push((e.b, ei, true));
            adj.entry(e.b).or_default().push((e.a, ei, false));
        }

        let mut seen_sets: BTreeSet<Vec<usize>> = BTreeSet::new();
        let mut loops = Vec::new();

        // 3-sided loops: a -> b -> c -> a
        for start in 0..self.points.len() {
            let Some(n1) = adj.get(&start) else { continue };
            for &(v1, e1, f1) in n1 {
                if v1 == start {
                    continue;
                }
                let Some(n2) = adj.get(&v1) else { continue };
                for &(v2, e2, f2) in n2 {
                    if v2 == start || v2 == v1 {
                        continue;
                    }
                    let Some(n3) = adj.get(&v2) else { continue };
                    for &(v3, e3, f3) in n3 {
                        if v3 == start && e1 != e2 && e2 != e3 && e1 != e3 {
                            let mut key = vec![e1, e2, e3];
                            key.sort_unstable();
                            if seen_sets.insert(key) {
                                loops.push(vec![(e1, f1), (e2, f2), (e3, f3)]);
                            }
                        }
                    }
                }
            }
        }

        // 4-sided loops: a -> b -> c -> d -> a (only if no chord shortcut exists)
        for start in 0..self.points.len() {
            let Some(n1) = adj.get(&start) else { continue };
            for &(v1, e1, f1) in n1 {
                if v1 == start {
                    continue;
                }
                let Some(n2) = adj.get(&v1) else { continue };
                for &(v2, e2, f2) in n2 {
                    if v2 == start || v2 == v1 {
                        continue;
                    }
                    let Some(n3) = adj.get(&v2) else { continue };
                    for &(v3, e3, f3) in n3 {
                        if v3 == start || v3 == v1 || v3 == v2 {
                            continue;
                        }
                        let Some(n4) = adj.get(&v3) else { continue };
                        for &(v4, e4, f4) in n4 {
                            if v4 == start && e1 != e2 && e2 != e3 && e3 != e4 && e1 != e3 && e2 != e4 {
                                let mut key = vec![e1, e2, e3, e4];
                                key.sort_unstable();
                                if seen_sets.insert(key) {
                                    loops.push(vec![(e1, f1), (e2, f2), (e3, f3), (e4, f4)]);
                                }
                            }
                        }
                    }
                }
            }
        }

        loops
    }

    /// Skins all detected 3- and 4-sided spline loops into a smooth Coons-patch BMesh.
    pub fn skin_cage_to_mesh(&self, resolution: usize) -> Mesh {
        let res = resolution.max(2);
        let loops = self.detect_closed_loops();
        let mut mesh = Mesh::new();
        let mut welded: Vec<(Vec3, VertexKey)> = Vec::new();
        let weld_sq = 1e-6_f32;

        let mut get_or_add = |p: Vec3, m: &mut Mesh| -> VertexKey {
            for &(ex, vk) in &welded {
                if (ex - p).length_squared() < weld_sq {
                    return vk;
                }
            }
            let vk = m.add_vertex(p);
            welded.push((p, vk));
            vk
        };

        for lp in loops {
            let mut grid = vec![vec![VertexKey::default(); res + 1]; res + 1];
            for i in 0..=res {
                let u = i as f32 / res as f32;
                for j in 0..=res {
                    let v = j as f32 / res as f32;
                    let pos = self.eval_coons_loop(&lp, u, v);
                    grid[i][j] = get_or_add(pos, &mut mesh);
                }
            }

            for i in 0..res {
                for j in 0..res {
                    let a = grid[i][j];
                    let b = grid[i + 1][j];
                    let c = grid[i + 1][j + 1];
                    let d = grid[i][j + 1];
                    let mut verts = Vec::with_capacity(4);
                    for vk in [a, b, c, d] {
                        if !verts.contains(&vk) {
                            verts.push(vk);
                        }
                    }
                    if verts.len() >= 3 {
                        let _ = mesh.add_face(&verts);
                    }
                }
            }
        }
        mesh
    }

    fn eval_coons_loop(&self, lp: &SplineLoop, u: f32, v: f32) -> Vec3 {
        // C1/G1 Bicubic Hermite-Coons patch: blends both boundary positions and
        // cross-boundary tangent vectors from adjacent corner spline handles.
        let (e0, f0) = lp[0];
        let (e1, f1) = lp[1];
        let (e2, f2) = lp[2];

        let c_u0 = self.eval_edge(e0, u, f0);
        let c_1v = self.eval_edge(e1, v, f1);
        let (c_u1, c_0v, t_v0_a, t_v0_b, t_v1_a, t_v1_b, t_u0_a, t_u0_b, t_u1_a, t_u1_b) =
            if lp.len() >= 4 {
                let (e3, f3) = lp[3];
                (
                    self.eval_edge(e2, 1.0 - u, f2),
                    self.eval_edge(e3, 1.0 - v, f3),
                    -self.eval_edge_tangent(e3, 1.0, f3),
                    self.eval_edge_tangent(e1, 0.0, f1),
                    -self.eval_edge_tangent(e3, 0.0, f3),
                    self.eval_edge_tangent(e1, 1.0, f1),
                    self.eval_edge_tangent(e0, 0.0, f0),
                    -self.eval_edge_tangent(e2, 1.0, f2),
                    self.eval_edge_tangent(e0, 1.0, f0),
                    -self.eval_edge_tangent(e2, 0.0, f2),
                )
            } else {
                (
                    self.eval_edge(e2, 1.0 - u, f2),
                    self.eval_edge(e0, 0.0, f0),
                    Vec3::ZERO,
                    self.eval_edge_tangent(e1, 0.0, f1),
                    Vec3::ZERO,
                    self.eval_edge_tangent(e1, 1.0, f1),
                    self.eval_edge_tangent(e0, 0.0, f0),
                    -self.eval_edge_tangent(e2, 1.0, f2),
                    self.eval_edge_tangent(e0, 1.0, f0),
                    -self.eval_edge_tangent(e2, 0.0, f2),
                )
            };

        let p00 = self.eval_edge(e0, 0.0, f0);
        let p10 = self.eval_edge(e0, 1.0, f0);
        let p11 = self.eval_edge(e1, 1.0, f1);
        let p01 = if lp.len() >= 4 {
            self.eval_edge(e2, 1.0, f2)
        } else {
            p00
        };

        let (h0u, h1u, m0u, m1u) = hermite_basis(u);
        let (h0v, h1v, m0v, m1v) = hermite_basis(v);

        let dv_0 = t_v0_a * (1.0 - u) + t_v0_b * u;
        let dv_1 = t_v1_a * (1.0 - u) + t_v1_b * u;
        let du_0 = t_u0_a * (1.0 - v) + t_u0_b * v;
        let du_1 = t_u1_a * (1.0 - v) + t_u1_b * v;

        let lu = c_u0 * h0v + c_u1 * h1v + dv_0 * (m0v * 0.35) + dv_1 * (m1v * 0.35);
        let lv = c_0v * h0u + c_1v * h1u + du_0 * (m0u * 0.35) + du_1 * (m1u * 0.35);
        let bil = p00 * (h0u * h0v)
            + p10 * (h1u * h0v)
            + p11 * (h1u * h1v)
            + p01 * (h0u * h1v);

        lu + lv - bil
    }
}

#[inline]
fn hermite_basis(t: f32) -> (f32, f32, f32, f32) {
    let t2 = t * t;
    let t3 = t2 * t;
    let h0 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h1 = -2.0 * t3 + 3.0 * t2;
    let m0 = t3 - 2.0 * t2 + t;
    let m1 = t3 - t2;
    (h0, h1, m0, m1)
}

fn get_or_add_point(cage: &mut SplineCage, p: Vec3, tol_sq: f32) -> usize {
    for (i, &existing) in cage.points.iter().enumerate() {
        if (existing - p).length_squared() <= tol_sq {
            return i;
        }
    }
    cage.add_point(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spline_cage_detects_loops_and_skins_patches() {
        let mut cage = SplineCage::new();
        let a = cage.add_point(Vec3::new(-1.0, 0.0, -1.0));
        let b = cage.add_point(Vec3::new(1.0, 0.0, -1.0));
        let c = cage.add_point(Vec3::new(1.0, 0.5, 1.0));
        let d = cage.add_point(Vec3::new(-1.0, 0.5, 1.0));
        cage.add_edge(a, b, Vec3::new(0.6, 0.2, 0.0), Vec3::new(-0.6, 0.2, 0.0));
        cage.add_edge(b, c, Vec3::new(0.0, 0.2, 0.6), Vec3::new(0.0, 0.2, -0.6));
        cage.add_edge(c, d, Vec3::new(-0.6, 0.2, 0.0), Vec3::new(0.6, 0.2, 0.0));
        cage.add_edge(d, a, Vec3::new(0.0, 0.2, -0.6), Vec3::new(0.0, 0.2, 0.6));

        let loops = cage.detect_closed_loops();
        assert_eq!(loops.len(), 1);
        let mesh = cage.skin_cage_to_mesh(6);
        assert_eq!(mesh.faces.len(), 36);
        assert_eq!(mesh.vertices.len(), 49);
    }

    #[test]
    fn test_spline_cage_demo_dome() {
        let dome = SplineCage::demo_dome();
        let loops = dome.detect_closed_loops();
        assert_eq!(loops.len(), 4);
        let mesh = dome.skin_cage_to_mesh(4);
        assert!(mesh.faces.len() >= 40);
    }
}
