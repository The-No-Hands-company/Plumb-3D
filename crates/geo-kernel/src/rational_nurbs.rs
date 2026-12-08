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
}
