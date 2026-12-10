use crate::mesh::{Mesh, MeshError};
use core_math::{Vec2, Vec3};

/// Arbitrary-degree `(degree_u, degree_v)` rational NURBS surface with per-control-point
/// homogeneous weights `w` and explicit knot vectors `knots_u` / `knots_v`.
#[derive(Debug, Clone)]
pub struct RationalNurbsSurface {
    pub degree_u: usize,
    pub degree_v: usize,
    /// Control grid `[u_idx][v_idx]` storing `(position, weight)`.
    pub control_points: Vec<Vec<(Vec3, f32)>>,
    pub knots_u: Vec<f32>,
    pub knots_v: Vec<f32>,
}

impl RationalNurbsSurface {
    /// Creates a rational NURBS surface with clamped uniform knot vectors.
    #[must_use]
    pub fn new(
        degree_u: usize,
        degree_v: usize,
        control_points: Vec<Vec<(Vec3, f32)>>,
    ) -> Option<Self> {
        let nu = control_points.len();
        let nv = control_points.first()?.len();
        if nu <= degree_u || nv <= degree_v || control_points.iter().any(|row| row.len() != nv) {
            return None;
        }
        let knots_u = Self::clamped_uniform_knots(nu, degree_u);
        let knots_v = Self::clamped_uniform_knots(nv, degree_v);
        Some(Self {
            degree_u,
            degree_v,
            control_points,
            knots_u,
            knots_v,
        })
    }

    /// Generates a clamped uniform knot vector of length `n + degree + 1` in `[0.0, 1.0]`.
    #[must_use]
    pub fn clamped_uniform_knots(n: usize, degree: usize) -> Vec<f32> {
        let m = n + degree + 1;
        let mut knots = Vec::with_capacity(m);
        let interior = n.saturating_sub(degree).max(1);
        for i in 0..m {
            if i <= degree {
                knots.push(0.0);
            } else if i >= n {
                knots.push(1.0);
            } else {
                knots.push((i - degree) as f32 / interior as f32);
            }
        }
        knots
    }

    /// Evaluates Cox–de Boor B-spline basis function `N_{i,p}(t)`.
    #[must_use]
    pub fn basis(i: usize, p: usize, t: f32, knots: &[f32]) -> f32 {
        if p == 0 {
            let t0 = knots[i];
            let t1 = knots[i + 1];
            let last = *knots.last().unwrap_or(&1.0);
            if (t >= t0 && t < t1) || ((t - last).abs() < 1e-6 && (t1 - last).abs() < 1e-6 && t >= t0) {
                return 1.0;
            }
            return 0.0;
        }
        let d1 = knots[i + p] - knots[i];
        let d2 = knots[i + p + 1] - knots[i + 1];
        let term1 = if d1.abs() > 1e-9 {
            ((t - knots[i]) / d1) * Self::basis(i, p - 1, t, knots)
        } else {
            0.0
        };
        let term2 = if d2.abs() > 1e-9 {
            ((knots[i + p + 1] - t) / d2) * Self::basis(i + 1, p - 1, t, knots)
        } else {
            0.0
        };
        term1 + term2
    }

    /// Evaluates the rational NURBS surface point `S(u, v)` for `(u, v) in [0, 1]^2`.
    #[must_use]
    pub fn evaluate(&self, u: f32, v: f32) -> Vec3 {
        let u = u.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let nu = self.control_points.len();
        let nv = self.control_points[0].len();

        let mut num = Vec3::ZERO;
        let mut den = 0.0_f32;
        for i in 0..nu {
            let bu = Self::basis(i, self.degree_u, u, &self.knots_u);
            if bu == 0.0 {
                continue;
            }
            for j in 0..nv {
                let bv = Self::basis(j, self.degree_v, v, &self.knots_v);
                if bv == 0.0 {
                    continue;
                }
                let (pt, w) = self.control_points[i][j];
                let r = bu * bv * w.max(1e-6);
                num += pt * r;
                den += r;
            }
        }
        if den > 1e-9 {
            num / den
        } else {
            self.control_points[0][0].0
        }
    }

    /// Evaluates the surface normal at `(u, v)` via central finite differences.
    #[must_use]
    pub fn evaluate_normal(&self, u: f32, v: f32) -> Vec3 {
        let eps = 1e-3;
        let du = self.evaluate((u + eps).min(1.0), v) - self.evaluate((u - eps).max(0.0), v);
        let dv = self.evaluate(u, (v + eps).min(1.0)) - self.evaluate(u, (v - eps).max(0.0));
        let n = du.cross(dv).normalize_or_zero();
        if n.length_squared() > 1e-10 {
            n
        } else {
            Vec3::Y
        }
    }

    /// Tessellates the rational NURBS surface into a quad `Mesh` with UVs and normals.
    #[must_use = "handle or propagate the result"]
    pub fn tessellate_to_mesh(&self, u_steps: usize, v_steps: usize) -> Result<Mesh, MeshError> {
        let us = u_steps.clamp(2, 128);
        let vs = v_steps.clamp(2, 128);
        let mut mesh = Mesh::new();
        let mut grid = Vec::with_capacity(us + 1);

        for iu in 0..=us {
            let u = iu as f32 / us as f32;
            let mut row = Vec::with_capacity(vs + 1);
            for iv in 0..=vs {
                let v = iv as f32 / vs as f32;
                let pos = self.evaluate(u, v);
                let vk = mesh.add_vertex_with_uv(pos, Vec2::new(u, v));
                if let Some(vert) = mesh.vertices.get_mut(vk) {
                    vert.normal = self.evaluate_normal(u, v);
                }
                row.push(vk);
            }
            grid.push(row);
        }

        for iu in 0..us {
            for iv in 0..vs {
                let _ = mesh.add_face(&[
                    grid[iu][iv],
                    grid[iu + 1][iv],
                    grid[iu + 1][iv + 1],
                    grid[iu][iv + 1],
                ]);
            }
        }
        mesh.update_normals();
        Ok(mesh)
    }

    /// Evaluates `(S(u, v), dS/du, dS/dv)` via central finite differences clamped to `[0, 1]`.
    #[must_use]
    pub fn evaluate_partials(&self, u: f32, v: f32) -> (Vec3, Vec3, Vec3) {
        let eps = 1e-3_f32;
        let p = self.evaluate(u, v);
        let u0 = (u - eps).max(0.0);
        let u1 = (u + eps).min(1.0);
        let v0 = (v - eps).max(0.0);
        let v1 = (v + eps).min(1.0);
        let du = (self.evaluate(u1, v) - self.evaluate(u0, v)) / (u1 - u0).max(1e-5);
        let dv = (self.evaluate(u, v1) - self.evaluate(u, v0)) / (v1 - v0).max(1e-5);
        (p, du, dv)
    }

    /// Predictor-corrector Surface-Surface Intersection (SSI) marching between `self` and `other`.
    ///
    /// Finds intersection seeds on a coarse grid, refines each seed via damped Gauss-Newton,
    /// and marches along the tangent `N_a x N_b` with Newton correction.
    #[must_use]
    pub fn intersect_predictor_corrector(
        &self,
        other: &RationalNurbsSurface,
        seed_res: usize,
        step_size: f32,
        max_steps: usize,
    ) -> Vec<Vec<RationalSsiPoint>> {
        let n = seed_res.clamp(4, 32);
        let step = step_size.clamp(0.005, 0.25);
        let mut branches = Vec::new();
        let mut visited: Vec<Vec3> = Vec::new();

        for i in 0..=n {
            let ua = i as f32 / n as f32;
            for j in 0..=n {
                let va = j as f32 / n as f32;
                let pa = self.evaluate(ua, va);
                let Some(seed_b) = coarse_closest_uv(other, pa, n) else {
                    continue;
                };
                let Some(seed) = refine_ssi_pair(self, other, Vec2::new(ua, va), seed_b) else {
                    continue;
                };
                if visited.iter().any(|&p| (p - seed.point).length() < step * 2.0) {
                    continue;
                }
                let branch = march_ssi_branch(self, other, seed, step, max_steps);
                for pt in &branch {
                    visited.push(pt.point);
                }
                if branch.len() >= 2 {
                    branches.push(branch);
                }
            }
        }
        branches
    }
}

/// One traced point along a Surface-Surface Intersection (SSI) curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RationalSsiPoint {
    pub point: Vec3,
    pub uv_a: Vec2,
    pub uv_b: Vec2,
}

fn coarse_closest_uv(surf: &RationalNurbsSurface, target: Vec3, n: usize) -> Option<Vec2> {
    let mut best_uv = None;
    let mut best_d2 = f32::MAX;
    for i in 0..=n {
        let u = i as f32 / n as f32;
        for j in 0..=n {
            let v = j as f32 / n as f32;
            let d2 = (surf.evaluate(u, v) - target).length_squared();
            if d2 < best_d2 {
                best_d2 = d2;
                best_uv = Some(Vec2::new(u, v));
            }
        }
    }
    best_uv
}

fn refine_ssi_pair(
    a: &RationalNurbsSurface,
    b: &RationalNurbsSurface,
    mut uv_a: Vec2,
    mut uv_b: Vec2,
) -> Option<RationalSsiPoint> {
    for _ in 0..10 {
        let (pa, dua, dva) = a.evaluate_partials(uv_a.x, uv_a.y);
        let (pb, dub, dvb) = b.evaluate_partials(uv_b.x, uv_b.y);
        let r = pa - pb;
        if r.length() < 1e-4 {
            return Some(RationalSsiPoint {
                point: (pa + pb) * 0.5,
                uv_a,
                uv_b,
            });
        }
        let denom = dua.length_squared()
            + dva.length_squared()
            + dub.length_squared()
            + dvb.length_squared()
            + 1e-4;
        uv_a.x = (uv_a.x - r.dot(dua) / denom).clamp(0.0, 1.0);
        uv_a.y = (uv_a.y - r.dot(dva) / denom).clamp(0.0, 1.0);
        uv_b.x = (uv_b.x + r.dot(dub) / denom).clamp(0.0, 1.0);
        uv_b.y = (uv_b.y + r.dot(dvb) / denom).clamp(0.0, 1.0);
    }
    let pa = a.evaluate(uv_a.x, uv_a.y);
    let pb = b.evaluate(uv_b.x, uv_b.y);
    ((pa - pb).length() < 0.02).then_some(RationalSsiPoint {
        point: (pa + pb) * 0.5,
        uv_a,
        uv_b,
    })
}

fn march_ssi_branch(
    a: &RationalNurbsSurface,
    b: &RationalNurbsSurface,
    seed: RationalSsiPoint,
    step_size: f32,
    max_steps: usize,
) -> Vec<RationalSsiPoint> {
    let mut pts = vec![seed];
    let mut cur = seed;
    for _ in 0..max_steps {
        let (_, dua, dva) = a.evaluate_partials(cur.uv_a.x, cur.uv_a.y);
        let (_, dub, dvb) = b.evaluate_partials(cur.uv_b.x, cur.uv_b.y);
        let tangent = dua.cross(dva).cross(dub.cross(dvb));
        if tangent.length_squared() < 1e-8 {
            break;
        }
        let dir = tangent.normalize() * step_size;
        let pred_a = Vec2::new(
            (cur.uv_a.x + dir.dot(dua) / dua.length_squared().max(1e-4)).clamp(0.0, 1.0),
            (cur.uv_a.y + dir.dot(dva) / dva.length_squared().max(1e-4)).clamp(0.0, 1.0),
        );
        let pred_b = Vec2::new(
            (cur.uv_b.x + dir.dot(dub) / dub.length_squared().max(1e-4)).clamp(0.0, 1.0),
            (cur.uv_b.y + dir.dot(dvb) / dvb.length_squared().max(1e-4)).clamp(0.0, 1.0),
        );
        let Some(next) = refine_ssi_pair(a, b, pred_a, pred_b) else {
            break;
        };
        if (next.point - cur.point).length() < 1e-4
            || ((next.point - seed.point).length() < step_size * 0.5 && pts.len() > 4)
        {
            break;
        }
        pts.push(next);
        cur = next;
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rational_nurbs_when_weighted_arch_should_bend_toward_high_weight_pole() {
        let make_grid = |w_mid: f32| {
            vec![
                vec![(Vec3::new(0.0, 0.0, 0.0), 1.0), (Vec3::new(0.0, 0.0, 2.0), 1.0)],
                vec![(Vec3::new(1.0, 2.0, 0.0), w_mid), (Vec3::new(1.0, 2.0, 2.0), w_mid)],
                vec![(Vec3::new(2.0, 0.0, 0.0), 1.0), (Vec3::new(2.0, 0.0, 2.0), 1.0)],
            ]
        };
        let low = RationalNurbsSurface::new(2, 1, make_grid(1.0)).expect("low weight nurbs");
        let high = RationalNurbsSurface::new(2, 1, make_grid(8.0)).expect("high weight nurbs");
        assert!(high.evaluate(0.5, 0.5).y > low.evaluate(0.5, 0.5).y + 0.3);

        let mesh = high.tessellate_to_mesh(8, 4).expect("tessellate nurbs");
        assert_eq!(mesh.faces.len(), 32);
    }

    #[test]
    fn test_rational_ssi_when_intersecting_planes_should_march_branch() {
        let plane_a = RationalNurbsSurface::new(
            1,
            1,
            vec![
                vec![
                    (Vec3::new(-1.0, 0.0, -1.0), 1.0),
                    (Vec3::new(-1.0, 0.0, 1.0), 1.0),
                ],
                vec![
                    (Vec3::new(1.0, 0.0, -1.0), 1.0),
                    (Vec3::new(1.0, 0.0, 1.0), 1.0),
                ],
            ],
        )
        .expect("plane A");
        let plane_b = RationalNurbsSurface::new(
            1,
            1,
            vec![
                vec![
                    (Vec3::new(0.0, -1.0, -1.0), 1.0),
                    (Vec3::new(0.0, -1.0, 1.0), 1.0),
                ],
                vec![
                    (Vec3::new(0.0, 1.0, -1.0), 1.0),
                    (Vec3::new(0.0, 1.0, 1.0), 1.0),
                ],
            ],
        )
        .expect("plane B");
        let branches = plane_a.intersect_predictor_corrector(&plane_b, 8, 0.1, 20);
        assert!(!branches.is_empty());
        for pt in &branches[0] {
            assert!(pt.point.x.abs() < 0.02);
            assert!(pt.point.y.abs() < 0.02);
        }
    }
}
