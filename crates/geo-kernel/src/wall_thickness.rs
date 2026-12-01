//! Wall Thickness & Thin-Wall Diagnostics (v2.32.0).
//!
//! Casts inward rays along `-vertex.normal` against mesh triangles to measure
//! local wall thickness at every vertex, flag thin-wall regions, and optionally
//! bake a diagnostic thickness heatmap into vertex `color` RGBA.

use core_math::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct WallThicknessSettings {
    /// Minimum acceptable wall thickness in world units.
    pub min_threshold: f32,
    /// Maximum raycast probe distance.
    pub max_probe_distance: f32,
    /// When true, bakes Red/Yellow/Green thickness heatmap into vertex `color`.
    pub bake_heatmap_to_polypaint: bool,
}

impl Default for WallThicknessSettings {
    fn default() -> Self {
        Self {
            min_threshold: 0.25,
            max_probe_distance: 20.0,
            bake_heatmap_to_polypaint: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WallThicknessReport {
    pub sampled_vertices: usize,
    pub thin_vertices: usize,
    pub min_thickness: f32,
    pub mean_thickness: f32,
}

fn ray_triangle_hit(orig: Vec3, dir: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let e1 = b - a;
    let e2 = c - a;
    let h = dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-7 {
        return None;
    }
    let inv_det = 1.0 / det;
    let s = orig - a;
    let u = inv_det * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = inv_det * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = inv_det * e2.dot(q);
    if t > 1e-4 {
        Some(t)
    } else {
        None
    }
}

impl Mesh {
    /// Evaluates local wall thickness at every vertex via inward normal raycasting.
    pub fn analyze_wall_thickness(
        &mut self,
        settings: &WallThicknessSettings,
    ) -> WallThicknessReport {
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
            return WallThicknessReport::default();
        }

        let mut sampled_vertices = 0usize;
        let mut thin_vertices = 0usize;
        let mut min_thickness = f32::MAX;
        let mut sum_thickness = 0.0_f32;

        for (_, v) in &mut self.vertices {
            let inward = -v.normal.normalize_or_zero();
            if inward.length_squared() < 1e-6 {
                continue;
            }
            let ray_orig = v.position + inward * 1e-3;
            let mut best_t = settings.max_probe_distance;
            let mut hit_any = false;

            for tri in &tris {
                if let Some(t) = ray_triangle_hit(ray_orig, inward, tri[0], tri[1], tri[2]) {
                    if t < best_t {
                        best_t = t;
                        hit_any = true;
                    }
                }
            }

            let thickness = if hit_any {
                best_t + 1e-3
            } else {
                settings.max_probe_distance
            };
            sampled_vertices += 1;
            sum_thickness += thickness;
            if thickness < min_thickness {
                min_thickness = thickness;
            }
            if thickness < settings.min_threshold {
                thin_vertices += 1;
            }

            if settings.bake_heatmap_to_polypaint {
                let ratio = (thickness / settings.min_threshold.max(1e-4)).clamp(0.0, 2.0);
                v.color = if ratio < 1.0 {
                    // Red -> Yellow
                    [1.0, ratio, 0.1, 1.0]
                } else {
                    // Yellow -> Green/Cyan
                    let t = ratio - 1.0;
                    [1.0 - t * 0.8, 0.9, 0.1 + t * 0.6, 1.0]
                };
            }
        }

        WallThicknessReport {
            sampled_vertices,
            thin_vertices,
            min_thickness: if sampled_vertices > 0 { min_thickness } else { 0.0 },
            mean_thickness: if sampled_vertices > 0 {
                sum_thickness / sampled_vertices as f32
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
    fn test_wall_thickness_on_unit_cube() {
        let mut cube = Primitives::create_cube(2.0);
        let report = cube.analyze_wall_thickness(&WallThicknessSettings {
            min_threshold: 1.5,
            max_probe_distance: 10.0,
            bake_heatmap_to_polypaint: true,
        });
        assert_eq!(report.sampled_vertices, 8);
        assert!(report.min_thickness > 1.5);
        assert_eq!(report.thin_vertices, 0);
    }
}
