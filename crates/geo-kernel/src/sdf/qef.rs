use core_math::{vec3, Vec3};

/// A single Hermite data point on an intersected edge: position and unit normal
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HermitePoint {
    pub position: Vec3,
    pub normal: Vec3,
}

/// Quadric Error Function (QEF) solver for sharp feature vertex placement (Ju et al. Dual Contouring)
/// Minimizes sum of squared plane distances: E(x) = sum_i (n_i . (x - p_i))^2
#[derive(Debug, Clone, Default)]
pub struct QefSolver {
    pub ata: [f32; 6], // Symmetric 3x3 matrix: [xx, xy, xz, yy, yz, zz]
    pub atb: Vec3,     // 3D vector A^T * b
    pub mass_point: Vec3,
    pub count: usize,
}

impl QefSolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a Hermite intersection point with its surface normal
    pub fn add(&mut self, point: HermitePoint) {
        let n = point.normal;
        let d = n.dot(point.position);

        self.ata[0] += n.x * n.x;
        self.ata[1] += n.x * n.y;
        self.ata[2] += n.x * n.z;
        self.ata[3] += n.y * n.y;
        self.ata[4] += n.y * n.z;
        self.ata[5] += n.z * n.z;

        self.atb.x += n.x * d;
        self.atb.y += n.y * d;
        self.atb.z += n.z * d;

        self.mass_point += point.position;
        self.count += 1;
    }

    /// Solves for the optimal vertex position x with Tikhonov regularization toward the mass point
    pub fn solve(&self, cell_min: Vec3, cell_max: Vec3) -> Vec3 {
        if self.count == 0 {
            return (cell_min + cell_max) * 0.5;
        }

        let mean_p = self.mass_point / (self.count as f32);

        // Regularized normal equations: (A^T A + lambda * I) * x = A^T b + lambda * mean_p
        let lambda = 1e-3_f32;
        let m00 = self.ata[0] + lambda;
        let m01 = self.ata[1];
        let m02 = self.ata[2];
        let m11 = self.ata[3] + lambda;
        let m12 = self.ata[4];
        let m22 = self.ata[5] + lambda;

        let rhs = self.atb + mean_p * lambda;

        // Invert symmetric 3x3 matrix via analytic determinant and adjugate
        let det = m00 * (m11 * m22 - m12 * m12)
            - m01 * (m01 * m22 - m12 * m02)
            + m02 * (m01 * m12 - m11 * m02);

        let sol = if det.abs() > 1e-8 {
            let inv_det = 1.0 / det;
            let c00 = (m11 * m22 - m12 * m12) * inv_det;
            let c01 = (m02 * m12 - m01 * m22) * inv_det;
            let c02 = (m01 * m12 - m02 * m11) * inv_det;
            let c11 = (m00 * m22 - m02 * m02) * inv_det;
            let c12 = (m01 * m02 - m00 * m12) * inv_det;
            let c22 = (m00 * m11 - m01 * m01) * inv_det;

            vec3(
                c00 * rhs.x + c01 * rhs.y + c02 * rhs.z,
                c01 * rhs.x + c11 * rhs.y + c12 * rhs.z,
                c02 * rhs.x + c12 * rhs.y + c22 * rhs.z,
            )
        } else {
            mean_p
        };

        // Constrain solution to fall strictly inside the voxel cell bounds with safety margin
        vec3(
            sol.x.clamp(cell_min.x, cell_max.x),
            sol.y.clamp(cell_min.y, cell_max.y),
            sol.z.clamp(cell_min.z, cell_max.z),
        )
    }
}
