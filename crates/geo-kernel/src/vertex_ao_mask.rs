//! Vertex Ambient Occlusion & Crevice Mask Generator (v2.34.0).
//!
//! Casts hemisphere rays around each vertex normal against the mesh's own
//! triangles to compute per-vertex ambient occlusion, baking either a crevice
//! sculpt mask (`v.sculpt_mask`) or grayscale AO into vertex `color`.

use core_math::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct VertexAoSettings {
    /// Number of hemisphere rays per vertex (clamped 4..=32).
    pub sample_count: usize,
    /// Maximum occlusion ray distance.
    pub max_distance: f32,
    /// Write `1.0 - ao` (crevice mask) into `Vertex::sculpt_mask`.
    pub write_to_mask: bool,
    /// Multiply/bake grayscale AO into `Vertex::color`.
    pub write_to_polypaint: bool,
}

impl Default for VertexAoSettings {
    fn default() -> Self {
        Self {
            sample_count: 12,
            max_distance: 2.0,
            write_to_mask: true,
            write_to_polypaint: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct VertexAoResult {
    pub sampled_vertices: usize,
    pub mean_ao: f32,
}

fn ray_hits_triangle(orig: Vec3, dir: Vec3, max_d: f32, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let e1 = b - a;
    let e2 = c - a;
    let h = dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-7 {
        return false;
    }
    let inv_det = 1.0 / det;
    let s = orig - a;
    let u = inv_det * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = s.cross(e1);
    let v = inv_det * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let t = inv_det * e2.dot(q);
    t > 1e-4 && t <= max_d
}

impl Mesh {
    /// Computes per-vertex hemisphere Ambient Occlusion and writes it to mask/polypaint.
    pub fn compute_vertex_ao(&mut self, settings: &VertexAoSettings) -> VertexAoResult {
        self.update_normals();
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        for (fk, _) in &self.faces {
            let vks = self.face_vertices(fk);
            if vks.len() < 3 {
                continue;
            }
            let p0 = self.vertices[vks[0]].position;
            for i in 1..(vks.len() - 1) {
                tris.push([
                    p0,
                    self.vertices[vks[i]].position,
                    self.vertices[vks[i + 1]].position,
                ]);
            }
        }

        if tris.is_empty() || self.vertices.is_empty() {
            return VertexAoResult::default();
        }

        let samples = settings.sample_count.clamp(4, 32);
        let max_d = settings.max_distance.max(0.05);
        let golden_angle = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());

        let mut sampled = 0usize;
        let mut sum_ao = 0.0_f32;

        for (_, v) in &mut self.vertices {
            let n = v.normal.normalize_or_zero();
            if n.length_squared() < 1e-6 {
                continue;
            }
            let t = if n.y.abs() < 0.99 {
                n.cross(Vec3::Y).normalize()
            } else {
                n.cross(Vec3::X).normalize()
            };
            let b = n.cross(t).normalize();

            let ray_orig = v.position + n * 1e-3;
            let mut occluded = 0usize;

            for i in 0..samples {
                // Fibonacci hemisphere distribution
                let y = ((i as f32 + 0.5) / samples as f32).clamp(0.05, 0.98);
                let r = (1.0 - y * y).sqrt();
                let phi = i as f32 * golden_angle;
                let dir = (t * (phi.cos() * r) + b * (phi.sin() * r) + n * y).normalize();

                if tris
                    .iter()
                    .any(|tri| ray_hits_triangle(ray_orig, dir, max_d, tri[0], tri[1], tri[2]))
                {
                    occluded += 1;
                }
            }

            let ao = 1.0 - (occluded as f32 / samples as f32);
            if settings.write_to_mask {
                v.sculpt_mask = (1.0 - ao).clamp(0.0, 1.0);
            }
            if settings.write_to_polypaint {
                v.color = [ao, ao, ao, 1.0];
            }
            sampled += 1;
            sum_ao += ao;
        }

        VertexAoResult {
            sampled_vertices: sampled,
            mean_ao: if sampled > 0 {
                sum_ao / sampled as f32
            } else {
                0.0
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_vertex_ao_on_convex_cube() {
        let mut cube = Primitives::create_cube(2.0);
        let res = cube.compute_vertex_ao(&VertexAoSettings::default());
        assert_eq!(res.sampled_vertices, 8);
        assert!(res.mean_ao > 0.85);
    }
}
