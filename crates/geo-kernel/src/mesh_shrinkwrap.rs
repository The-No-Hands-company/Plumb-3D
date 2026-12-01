//! Shrinkwrap & Surface Conform (v2.30.0).
//!
//! Projects unmasked vertices onto the nearest surface point of a target mesh
//! (or self-reprojected reference hull) with configurable blend strength and
//! surface offset, ideal for retopology snapping, armor fitting, and garment draping.

use core_math::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct ShrinkwrapSettings {
    /// Blend strength in [0.0, 1.0].
    pub strength: f32,
    /// Surface offset along the target triangle normal.
    pub offset: f32,
    /// Maximum projection distance; vertices farther than this are left unchanged if Some.
    pub max_distance: Option<f32>,
}

impl Default for ShrinkwrapSettings {
    fn default() -> Self {
        Self {
            strength: 1.0,
            offset: 0.0,
            max_distance: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ShrinkwrapResult {
    pub projected_vertices: usize,
    pub average_displacement: f32,
}

fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let tri_n = ab.cross(ac).normalize_or_zero();

    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, tri_n);
    }

    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, tri_n);
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, tri_n);
    }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, tri_n);
    }

    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, tri_n);
    }

    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, tri_n);
    }

    let denom = 1.0 / (va + vb + vc).max(1e-12);
    let v = vb * denom;
    let w = vc * denom;
    (a + ab * v + ac * w, tri_n)
}

impl Mesh {
    /// Projects unmasked vertices of `self` onto the closest surface points of `target`.
    pub fn shrinkwrap_to_target(
        &mut self,
        target: &Mesh,
        settings: &ShrinkwrapSettings,
    ) -> ShrinkwrapResult {
        // Collect triangles from target mesh.
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        for (fk, _) in &target.faces {
            let vks = target.face_vertices(fk);
            if vks.len() < 3 {
                continue;
            }
            let p0 = target.vertices[vks[0]].position;
            for i in 1..(vks.len() - 1) {
                let p1 = target.vertices[vks[i]].position;
                let p2 = target.vertices[vks[i + 1]].position;
                tris.push([p0, p1, p2]);
            }
        }

        if tris.is_empty() {
            return ShrinkwrapResult::default();
        }

        let str_mag = settings.strength.clamp(0.0, 1.0);
        let mut projected_vertices = 0;
        let mut total_disp = 0.0_f32;

        for (_, v) in &mut self.vertices {
            let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
            if unmasked < 1e-4 {
                continue;
            }

            let mut best_dist_sq = f32::MAX;
            let mut best_pt = v.position;
            let mut best_n = Vec3::Y;

            for tri in &tris {
                let (pt, n) = closest_point_on_triangle(v.position, tri[0], tri[1], tri[2]);
                let d_sq = (pt - v.position).length_squared();
                if d_sq < best_dist_sq {
                    best_dist_sq = d_sq;
                    best_pt = pt;
                    best_n = n;
                }
            }

            let dist = best_dist_sq.sqrt();
            if let Some(max_d) = settings.max_distance {
                if dist > max_d {
                    continue;
                }
            }

            let target_pos = best_pt + best_n * settings.offset;
            let new_pos = v.position.lerp(target_pos, str_mag * unmasked);
            let disp = (new_pos - v.position).length();
            if disp > 1e-6 {
                v.position = new_pos;
                projected_vertices += 1;
                total_disp += disp;
            }
        }

        if projected_vertices > 0 {
            self.update_normals();
        }

        ShrinkwrapResult {
            projected_vertices,
            average_displacement: if projected_vertices > 0 {
                total_disp / projected_vertices as f32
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
    fn test_shrinkwrap_cube_to_sphere() {
        let mut cube = Primitives::create_cube(3.0);
        let sphere = Primitives::create_uv_sphere(1.0, 16, 12);

        let res = cube.shrinkwrap_to_target(&sphere, &ShrinkwrapSettings::default());
        assert_eq!(res.projected_vertices, 8);
        for (_, v) in &cube.vertices {
            assert!((v.position.length() - 1.0).abs() < 0.15);
        }
    }
}
