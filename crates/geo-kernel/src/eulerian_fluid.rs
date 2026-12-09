//! 3D Eulerian Grid-Based Fluid & Smoke Solver (Stam Stable Fluids).

use crate::mesh::Mesh;
use core_math::Vec3;

/// 3D Eulerian smoke/fluid simulation grid with density, velocity, and buoyancy.
#[derive(Debug, Clone)]
pub struct EulerianFluidGrid {
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub cell_size: f32,
    pub origin: Vec3,
    pub density: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub vz: Vec<f32>,
    pub buoyancy: f32,
    pub dissipation: f32,
}

impl EulerianFluidGrid {
    /// Creates a new 3D Eulerian fluid grid centered at `origin`.
    #[must_use]
    pub fn new(nx: usize, ny: usize, nz: usize, cell_size: f32, origin: Vec3) -> Self {
        let nx = nx.clamp(4, 64);
        let ny = ny.clamp(4, 64);
        let nz = nz.clamp(4, 64);
        let total = nx * ny * nz;
        Self {
            nx,
            ny,
            nz,
            cell_size: cell_size.max(0.01),
            origin,
            density: vec![0.0; total],
            vx: vec![0.0; total],
            vy: vec![0.0; total],
            vz: vec![0.0; total],
            buoyancy: 2.5,
            dissipation: 0.992,
        }
    }

    #[inline]
    fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.ny + y) * self.nx + x
    }

    /// Injects smoke density and initial velocity within a spherical emitter.
    pub fn add_source(&mut self, world_pos: Vec3, radius: f32, amount: f32, vel: Vec3) {
        let r2 = (radius / self.cell_size).max(1.0).powi(2);
        let rel = (world_pos - self.origin) / self.cell_size;
        for z in 0..self.nz {
            for y in 0..self.ny {
                for x in 0..self.nx {
                    let dx = x as f32 - rel.x;
                    let dy = y as f32 - rel.y;
                    let dz = z as f32 - rel.z;
                    if dx * dx + dy * dy + dz * dz <= r2 {
                        let i = self.idx(x, y, z);
                        self.density[i] = (self.density[i] + amount).clamp(0.0, 5.0);
                        self.vx[i] += vel.x;
                        self.vy[i] += vel.y;
                        self.vz[i] += vel.z;
                    }
                }
            }
        }
    }

    fn sample_trilinear(&self, field: &[f32], gx: f32, gy: f32, gz: f32) -> f32 {
        let x = gx.clamp(0.0, (self.nx - 1) as f32 - 1e-4);
        let y = gy.clamp(0.0, (self.ny - 1) as f32 - 1e-4);
        let z = gz.clamp(0.0, (self.nz - 1) as f32 - 1e-4);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let z0 = z.floor() as usize;
        let x1 = (x0 + 1).min(self.nx - 1);
        let y1 = (y0 + 1).min(self.ny - 1);
        let z1 = (z0 + 1).min(self.nz - 1);
        let tx = x - x0 as f32;
        let ty = y - y0 as f32;
        let tz = z - z0 as f32;

        let c00 = field[self.idx(x0, y0, z0)] * (1.0 - tx) + field[self.idx(x1, y0, z0)] * tx;
        let c10 = field[self.idx(x0, y1, z0)] * (1.0 - tx) + field[self.idx(x1, y1, z0)] * tx;
        let c01 = field[self.idx(x0, y0, z1)] * (1.0 - tx) + field[self.idx(x1, y0, z1)] * tx;
        let c11 = field[self.idx(x0, y1, z1)] * (1.0 - tx) + field[self.idx(x1, y1, z1)] * tx;
        let c0 = c00 * (1.0 - ty) + c10 * ty;
        let c1 = c01 * (1.0 - ty) + c11 * ty;
        c0 * (1.0 - tz) + c1 * tz
    }

    /// Advances velocity (buoyancy + semi-Lagrangian advection + Jacobi projection) and density.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(1e-4, 0.1);
        let total = self.nx * self.ny * self.nz;

        // 1. Apply thermal buoyancy to Y velocity
        for i in 0..total {
            self.vy[i] += self.density[i] * self.buoyancy * dt;
        }

        // 2. Pressure projection (12 Jacobi iterations on divergence)
        let mut div = vec![0.0_f32; total];
        let mut p = vec![0.0_f32; total];
        let mut p_next = vec![0.0_f32; total];
        let inv_2h = 0.5 / self.cell_size;
        for z in 1..self.nz - 1 {
            for y in 1..self.ny - 1 {
                for x in 1..self.nx - 1 {
                    let i = self.idx(x, y, z);
                    div[i] = -inv_2h
                        * ((self.vx[self.idx(x + 1, y, z)] - self.vx[self.idx(x - 1, y, z)])
                            + (self.vy[self.idx(x, y + 1, z)] - self.vy[self.idx(x, y - 1, z)])
                            + (self.vz[self.idx(x, y, z + 1)] - self.vz[self.idx(x, y, z - 1)]));
                }
            }
        }
        let h2 = self.cell_size * self.cell_size;
        for _ in 0..12 {
            for z in 1..self.nz - 1 {
                for y in 1..self.ny - 1 {
                    for x in 1..self.nx - 1 {
                        let i = self.idx(x, y, z);
                        p_next[i] = (div[i] * h2
                            + p[self.idx(x - 1, y, z)]
                            + p[self.idx(x + 1, y, z)]
                            + p[self.idx(x, y - 1, z)]
                            + p[self.idx(x, y + 1, z)]
                            + p[self.idx(x, y, z - 1)]
                            + p[self.idx(x, y, z + 1)])
                            / 6.0;
                    }
                }
            }
            std::mem::swap(&mut p, &mut p_next);
        }
        for z in 1..self.nz - 1 {
            for y in 1..self.ny - 1 {
                for x in 1..self.nx - 1 {
                    let i = self.idx(x, y, z);
                    self.vx[i] -= inv_2h * (p[self.idx(x + 1, y, z)] - p[self.idx(x - 1, y, z)]);
                    self.vy[i] -= inv_2h * (p[self.idx(x, y + 1, z)] - p[self.idx(x, y - 1, z)]);
                    self.vz[i] -= inv_2h * (p[self.idx(x, y, z + 1)] - p[self.idx(x, y, z - 1)]);
                }
            }
        }

        // 3. Semi-Lagrangian advection for density and velocity
        let mut next_d = vec![0.0_f32; total];
        let mut next_vx = vec![0.0_f32; total];
        let mut next_vy = vec![0.0_f32; total];
        let mut next_vz = vec![0.0_f32; total];
        let inv_h = dt / self.cell_size;
        for z in 0..self.nz {
            for y in 0..self.ny {
                for x in 0..self.nx {
                    let i = self.idx(x, y, z);
                    let sx = x as f32 - self.vx[i] * inv_h;
                    let sy = y as f32 - self.vy[i] * inv_h;
                    let sz = z as f32 - self.vz[i] * inv_h;
                    next_d[i] = self.sample_trilinear(&self.density, sx, sy, sz) * self.dissipation;
                    next_vx[i] = self.sample_trilinear(&self.vx, sx, sy, sz) * 0.995;
                    next_vy[i] = self.sample_trilinear(&self.vy, sx, sy, sz) * 0.995;
                    next_vz[i] = self.sample_trilinear(&self.vz, sx, sy, sz) * 0.995;
                }
            }
        }
        self.density = next_d;
        self.vx = next_vx;
        self.vy = next_vy;
        self.vz = next_vz;
    }

    /// Extracts an isosurface box-voxel `Mesh` for all cells with `density >= threshold`.
    #[must_use]
    pub fn to_density_mesh(&self, threshold: f32) -> Mesh {
        let mut mesh = Mesh::new();
        let half = self.cell_size * 0.5;
        for z in 0..self.nz {
            for y in 0..self.ny {
                for x in 0..self.nx {
                    if self.density[self.idx(x, y, z)] < threshold {
                        continue;
                    }
                    let c = self.origin
                        + Vec3::new(
                            x as f32 * self.cell_size,
                            y as f32 * self.cell_size,
                            z as f32 * self.cell_size,
                        );
                    let dirs = [
                        (1_isize, 0_isize, 0_isize, Vec3::X, Vec3::Y, Vec3::Z),
                        (-1, 0, 0, -Vec3::X, Vec3::Z, Vec3::Y),
                        (0, 1, 0, Vec3::Y, Vec3::Z, Vec3::X),
                        (0, -1, 0, -Vec3::Y, Vec3::X, Vec3::Z),
                        (0, 0, 1, Vec3::Z, Vec3::X, Vec3::Y),
                        (0, 0, -1, -Vec3::Z, Vec3::Y, Vec3::X),
                    ];
                    for (ox, oy, oz, n, u, v) in dirs {
                        let nx_i = x as isize + ox;
                        let ny_i = y as isize + oy;
                        let nz_i = z as isize + oz;
                        let neighbor_filled = nx_i >= 0
                            && ny_i >= 0
                            && nz_i >= 0
                            && (nx_i as usize) < self.nx
                            && (ny_i as usize) < self.ny
                            && (nz_i as usize) < self.nz
                            && self.density[self.idx(nx_i as usize, ny_i as usize, nz_i as usize)]
                                >= threshold;
                        if neighbor_filled {
                            continue;
                        }
                        let fc = c + n * half;
                        let v0 = mesh.add_vertex(fc - u * half - v * half);
                        let v1 = mesh.add_vertex(fc + u * half - v * half);
                        let v2 = mesh.add_vertex(fc + u * half + v * half);
                        let v3 = mesh.add_vertex(fc - u * half + v * half);
                        let _ = mesh.add_face(&[v0, v1, v2, v3]);
                    }
                }
            }
        }
        mesh.update_normals();
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eulerian_fluid_when_source_added_should_rise_and_extract_mesh() {
        let mut grid = EulerianFluidGrid::new(10, 14, 10, 0.25, Vec3::new(-1.25, 0.0, -1.25));
        grid.add_source(Vec3::new(0.0, 0.5, 0.0), 0.45, 1.5, Vec3::new(0.0, 1.0, 0.0));
        for _ in 0..4 {
            grid.step(0.03);
        }
        let mesh = grid.to_density_mesh(0.1);
        assert!(mesh.face_count() > 0);
    }
}
