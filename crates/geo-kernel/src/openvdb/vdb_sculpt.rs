//! Local Sparse VDB / SDF Volumetric Sculpting Engine.
//!
//! Mutates `VdbGrid` level-set signed distance values directly within the brush bounding
//! volume (`smooth_min` Add Clay, `smooth_max` Carve, local SDF Smooth, and SDF Flatten),
//! eliminating polygonal triangle stretching and tearing.

use core_math::Vec3;

use super::grid::VdbGrid;
use crate::sculpt::{SculptBrush, SculptSettings};

#[inline]
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 1e-5 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

#[inline]
fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    -smooth_min(-a, -b, k)
}

impl VdbGrid {
    /// Fast sphere-tracing raycast against the sparse VDB level-set surface.
    #[must_use]
    pub fn raycast_sdf(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(Vec3, Vec3)> {
        let d_norm = dir.normalize_or_zero();
        if d_norm.length_squared() < 1e-6 || self.bricks.is_empty() {
            return None;
        }
        let (bmin, bmax) = self.world_bounds();
        let pad = Vec3::splat(self.voxel_size * 2.0);
        let lo = bmin - pad;
        let hi = bmax + pad;
        let mut t = 0.0_f32;
        for ax in 0..3 {
            let o = origin[ax];
            let d = d_norm[ax];
            if d.abs() < 1e-6 {
                if o < lo[ax] || o > hi[ax] {
                    return None;
                }
            } else {
                let mut t0 = (lo[ax] - o) / d;
                let mut t1 = (hi[ax] - o) / d;
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                t = t.max(t0);
            }
        }
        let step_min = (self.voxel_size * 0.45).max(0.01);
        for _ in 0..160 {
            if t > max_dist {
                return None;
            }
            let p = origin + d_norm * t;
            let sdf = self.sample_density(p);
            if sdf <= 0.002 {
                let n = self.sample_gradient(p).normalize_or_zero();
                return Some((p, if n.length_squared() > 1e-6 { n } else { -d_norm }));
            }
            t += sdf.max(step_min);
        }
        None
    }

    /// Applies a local volumetric SDF sculpt stamp centered at `hit_point` along `hit_normal`.
    /// When `motion_delta` is provided for drag/pull brushes (`SnakeHook`, `Grab`, `ElasticMove`),
    /// extrudes a smooth volumetric capsule along the drag vector.
    /// Returns the number of voxels touched in the sparse grid.
    pub fn apply_sculpt_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
        motion_delta: Option<Vec3>,
    ) -> usize {
        if !hit_point.is_finite() || !hit_normal.is_finite() {
            return 0;
        }
        let vs = self.voxel_size.max(0.005);
        let r = settings.radius.max(vs * 1.5);
        let is_drag_pull = matches!(
            settings.brush,
            SculptBrush::SnakeHook
                | SculptBrush::Grab
                | SculptBrush::ElasticMove
                | SculptBrush::Nudge
                | SculptBrush::Thumb
        );
        let drag_vec = if is_drag_pull {
            motion_delta
                .filter(|m| m.is_finite() && m.length_squared() > 1e-6)
                .map(|m| m.normalize() * (r * 0.45 * settings.strength.clamp(0.1, 1.5)).min(r * 0.8))
                .unwrap_or(hit_normal.normalize_or_zero() * (r * 0.25))
        } else {
            Vec3::ZERO
        };

        let pad = r + vs * 2.0;
        let lo_pt = hit_point.min(hit_point + drag_vec);
        let hi_pt = hit_point.max(hit_point + drag_vec);
        let min_g = ((lo_pt - Vec3::splat(pad)) / vs).floor();
        let max_g = ((hi_pt + Vec3::splat(pad)) / vs).ceil();

        let (gx0, gy0, gz0) = (min_g.x as i32, min_g.y as i32, min_g.z as i32);
        let (gx1, gy1, gz1) = (max_g.x as i32, max_g.y as i32, max_g.z as i32);

        let n_dir = hit_normal.normalize_or_zero();
        let str_mag = settings.strength.clamp(0.01, 1.5);
        let is_smooth = matches!(
            settings.brush,
            SculptBrush::Smooth | SculptBrush::Fairing | SculptBrush::SlideRelax
        );
        let is_flatten = matches!(
            settings.brush,
            SculptBrush::Flatten
                | SculptBrush::Scrape
                | SculptBrush::MultiPlaneScrape
                | SculptBrush::TrimDynamic
                | SculptBrush::TrimFlat
                | SculptBrush::PlanarFacet
                | SculptBrush::Polish
        );
        let is_carve_default = matches!(
            settings.brush,
            SculptBrush::Crease
                | SculptBrush::DrawSharp
                | SculptBrush::Chisel
                | SculptBrush::Trench
                | SculptBrush::Pinch
                | SculptBrush::Pore
        );
        let is_sharp_crease = matches!(
            settings.brush,
            SculptBrush::Crease | SculptBrush::DrawSharp | SculptBrush::Chisel | SculptBrush::Trench
        );
        let carve = is_carve_default ^ settings.invert;
        let is_noise = matches!(
            settings.brush,
            SculptBrush::DisplaceNoise | SculptBrush::Crumple | SculptBrush::Wave
        );
        let is_clay = matches!(
            settings.brush,
            SculptBrush::Clay
                | SculptBrush::ClayBuildup
                | SculptBrush::ClayStrips
                | SculptBrush::Layer
        );
        let is_inflate = matches!(settings.brush, SculptBrush::Inflate);
        let is_fill = matches!(settings.brush, SculptBrush::Fill);
        let is_terrace = matches!(settings.brush, SculptBrush::Terrace);
        let is_ridge = matches!(settings.brush, SculptBrush::Ridge);
        let is_blob = matches!(settings.brush, SculptBrush::Blob | SculptBrush::Spherize);
        let is_peaks = matches!(settings.brush, SculptBrush::Peaks);
        let is_magnet = matches!(settings.brush, SculptBrush::Magnet);
        let is_rake = matches!(settings.brush, SculptBrush::Rake);
        let rake_side = motion_delta
            .filter(|m| m.is_finite() && m.length_squared() > 1e-6)
            .map(|m| n_dir.cross(m.normalize()).normalize_or_zero())
            .filter(|s| s.length_squared() > 1e-4)
            .unwrap_or_else(|| {
                let up = if n_dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
                n_dir.cross(up).normalize_or_zero()
            });

        let smooth_k = (r * 0.25).max(vs);
        let base_stamp_r = r * (0.35 + str_mag * 0.35).clamp(0.25, 0.85);
        let stamp_r = if is_sharp_crease || is_ridge {
            (base_stamp_r * 0.55).max(vs * 1.1)
        } else if is_blob {
            (r * 0.65).max(vs * 1.5)
        } else {
            base_stamp_r
        };
        let clay_height = (r * 0.22 * str_mag).max(vs * 0.8);
        let stamp_center = if carve {
            hit_point
        } else if is_drag_pull {
            hit_point + drag_vec
        } else {
            hit_point + n_dir * (stamp_r * 0.25)
        };

        let eval_gx_slice = |gx: i32| -> Vec<(i32, i32, i32, f32)> {
            let mut slice_updates = Vec::new();
            for gy in gy0..=gy1 {
                for gz in gz0..=gz1 {
                    let wp = Vec3::new(gx as f32 * vs, gy as f32 * vs, gz as f32 * vs);
                    let dist = if is_drag_pull && drag_vec.length_squared() > 1e-6 {
                        let t_seg = ((wp - hit_point).dot(drag_vec) / drag_vec.length_squared())
                            .clamp(0.0, 1.0);
                        (wp - (hit_point + drag_vec * t_seg)).length()
                    } else {
                        (wp - hit_point).length()
                    };
                    if dist > r {
                        continue;
                    }
                    let weight = settings.falloff.evaluate((dist / r).clamp(0.0, 1.0));
                    let d = self.get_grid_voxel(gx, gy, gz);

                    let d_new = if is_smooth {
                        let avg = (self.get_grid_voxel(gx + 1, gy, gz)
                            + self.get_grid_voxel(gx - 1, gy, gz)
                            + self.get_grid_voxel(gx, gy + 1, gz)
                            + self.get_grid_voxel(gx, gy - 1, gz)
                            + self.get_grid_voxel(gx, gy, gz + 1)
                            + self.get_grid_voxel(gx, gy, gz - 1))
                            / 6.0;
                        let alpha = (str_mag * 0.65 * weight).clamp(0.0, 0.9);
                        d + (avg - d) * alpha
                    } else if is_flatten {
                        let d_plane = (wp - hit_point).dot(n_dir);
                        let target = if settings.invert {
                            smooth_min(d, d_plane, smooth_k)
                        } else {
                            smooth_max(d, d_plane, smooth_k)
                        };
                        let alpha = (str_mag * 0.6 * weight).clamp(0.0, 0.95);
                        d + (target - d) * alpha
                    } else if is_noise {
                        let freq = 8.0 / r;
                        let p = wp * freq;
                        let n_val = (p.x.sin() * p.y.cos() + p.z.sin()) * 0.5;
                        let delta = n_val * vs * str_mag * 1.4 * weight;
                        if settings.invert {
                            d + delta
                        } else {
                            d - delta
                        }
                    } else if is_clay {
                        let radial_d = ((wp - hit_point) - n_dir * (wp - hit_point).dot(n_dir))
                            .length()
                            - stamp_r;
                        let cap_plane = (wp - (hit_point + n_dir * clay_height)).dot(n_dir);
                        let clay_sdf = radial_d.max(cap_plane);
                        let blended = if settings.invert {
                            smooth_max(d, -clay_sdf, smooth_k * 0.4)
                        } else {
                            smooth_min(d, clay_sdf, smooth_k * 0.45)
                        };
                        let alpha = (str_mag * 0.7 * weight).clamp(0.05, 1.0);
                        d + (blended - d) * alpha
                    } else if is_inflate {
                        let delta = vs * str_mag * 1.35 * weight;
                        if settings.invert {
                            d + delta
                        } else {
                            d - delta
                        }
                    } else if is_fill {
                        let d_plane = (wp - hit_point).dot(n_dir);
                        if d > d_plane {
                            let target = smooth_min(d, d_plane, smooth_k * 0.6);
                            let alpha = (str_mag * 0.65 * weight).clamp(0.0, 0.95);
                            d + (target - d) * alpha
                        } else {
                            d
                        }
                    } else if is_terrace {
                        let step = (r * 0.22).max(vs);
                        let h = (wp - hit_point).dot(n_dir);
                        let q_h = (h / step).round() * step;
                        let alpha = (str_mag * 0.55 * weight).clamp(0.0, 0.9);
                        d + ((h - q_h) * 0.5) * alpha
                    } else if is_peaks {
                        let h = (wp - hit_point).dot(n_dir);
                        let boost = h * str_mag * 0.45 * weight;
                        if settings.invert {
                            d + boost
                        } else {
                            d - boost
                        }
                    } else if is_magnet {
                        let d_mag = (wp - hit_point).length() - stamp_r * 0.75;
                        let blended = if settings.invert {
                            smooth_max(d, -d_mag, smooth_k * 0.8)
                        } else {
                            smooth_min(d, d_mag, smooth_k * 0.8)
                        };
                        let alpha = (str_mag * 0.65 * weight).clamp(0.05, 0.95);
                        d + (blended - d) * alpha
                    } else if is_rake {
                        let lat = (wp - hit_point).dot(rake_side);
                        let grooves = (lat * std::f32::consts::TAU / (r * 0.32).max(vs * 2.0)).cos();
                        let delta = grooves * vs * str_mag * 1.5 * weight;
                        if settings.invert {
                            d - delta
                        } else {
                            d + delta
                        }
                    } else {
                        let d_sphere = if is_drag_pull {
                            dist - stamp_r * 0.85
                        } else {
                            (wp - stamp_center).length() - stamp_r
                        };
                        let k_carve = if is_sharp_crease {
                            smooth_k * 0.25
                        } else {
                            smooth_k * 0.65
                        };
                        let k_add = if is_ridge {
                            smooth_k * 0.35
                        } else {
                            smooth_k
                        };
                        let blended = if carve {
                            smooth_max(d, -d_sphere, k_carve)
                        } else {
                            smooth_min(d, d_sphere, k_add)
                        };
                        let alpha = (str_mag * 0.75 * weight).clamp(0.05, 1.0);
                        d + (blended - d) * alpha
                    };

                    if (d_new - d).abs() > 1e-6 {
                        slice_updates.push((gx, gy, gz, d_new));
                    }
                }
            }
            slice_updates
        };

        let updates: Vec<(i32, i32, i32, f32)> = if (gx1 - gx0 + 1) > 4 {
            use rayon::prelude::*;
            (gx0..=gx1).into_par_iter().flat_map(eval_gx_slice).collect()
        } else {
            (gx0..=gx1).flat_map(eval_gx_slice).collect()
        };

        let count = updates.len();
        for (gx, gy, gz, val) in updates {
            self.set_grid_voxel(gx, gy, gz, val);
        }
        count
    }

    /// Bakes volumetric SDF cavity shading into `mesh` vertex colors for tactile clay depth.
    pub fn bake_cavity_clay_tint(
        &self,
        mesh: &mut crate::mesh::Mesh,
        base_color: [f32; 4],
        crevice_color: [f32; 4],
        strength: f32,
    ) {
        let vs = self.voxel_size.max(0.005);
        let s = strength.clamp(0.0, 1.0);
        let sample_tint = |p: Vec3| -> [f32; 4] {
            let c = self.sample_density(p);
            let avg = (self.sample_density(p + Vec3::X * vs)
                + self.sample_density(p - Vec3::X * vs)
                + self.sample_density(p + Vec3::Y * vs)
                + self.sample_density(p - Vec3::Y * vs)
                + self.sample_density(p + Vec3::Z * vs)
                + self.sample_density(p - Vec3::Z * vs))
                / 6.0;
            let cavity = (-(avg - c) / vs).clamp(0.0, 1.0) * s;
            [
                base_color[0] + (crevice_color[0] - base_color[0]) * cavity,
                base_color[1] + (crevice_color[1] - base_color[1]) * cavity,
                base_color[2] + (crevice_color[2] - base_color[2]) * cavity,
                base_color[3],
            ]
        };
        if mesh.vertices.len() > 1_000 {
            use rayon::prelude::*;
            let colors: Vec<(crate::mesh::VertexKey, [f32; 4])> = mesh
                .vertices
                .iter()
                .par_bridge()
                .map(|(vk, v)| (vk, sample_tint(v.position)))
                .collect();
            for (vk, col) in colors {
                if let Some(v) = mesh.vertices.get_mut(vk) {
                    v.color = col;
                }
            }
        } else {
            for (_, v) in mesh.vertices.iter_mut() {
                v.color = sample_tint(v.position);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openvdb::level_set::create_level_set_sphere;

    #[test]
    fn test_vdb_sculpt_add_carve_smooth_and_extract() {
        let mut grid = create_level_set_sphere(Vec3::ZERO, 1.2, 0.12, 3.0);
        let add_settings = SculptSettings {
            brush: SculptBrush::Draw,
            radius: 0.6,
            strength: 0.8,
            ..Default::default()
        };
        assert!(grid.apply_sculpt_brush(Vec3::Y * 1.2, Vec3::Y, &add_settings, None) > 0);

        let carve_settings = SculptSettings {
            brush: SculptBrush::Draw,
            radius: 0.5,
            strength: 0.8,
            invert: true,
            ..Default::default()
        };
        assert!(grid.apply_sculpt_brush(Vec3::X * 1.2, Vec3::X, &carve_settings, None) > 0);

        let snake_settings = SculptSettings {
            brush: SculptBrush::SnakeHook,
            radius: 0.5,
            strength: 0.8,
            ..Default::default()
        };
        assert!(grid.apply_sculpt_brush(Vec3::Z * 1.2, Vec3::Z, &snake_settings, Some(Vec3::Z)) > 0);

        let smooth_settings = SculptSettings {
            brush: SculptBrush::Smooth,
            radius: 0.7,
            strength: 0.7,
            ..Default::default()
        };
        let _ = grid.apply_sculpt_brush(Vec3::Y * 1.2, Vec3::Y, &smooth_settings, None);

        let mesh = grid.extract_isosurface(0.0);
        assert!(!mesh.faces.is_empty());
        assert!(mesh.faces.iter().all(|(_, f)| f.normal.length_squared() > 1e-6));
        let ray = core_math::Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y);
        assert!(mesh.raycast(&ray, &core_math::Mat4::IDENTITY).is_some());
    }

    #[test]
    fn test_vdb_sculpt_clay_inflate_fill_terrace() {
        let mut grid = create_level_set_sphere(Vec3::ZERO, 1.2, 0.12, 3.0);
        for brush in [
            SculptBrush::Clay,
            SculptBrush::Inflate,
            SculptBrush::Fill,
            SculptBrush::Terrace,
            SculptBrush::Crease,
            SculptBrush::Ridge,
            SculptBrush::Blob,
            SculptBrush::Peaks,
            SculptBrush::Magnet,
            SculptBrush::Rake,
        ] {
            let settings = SculptSettings {
                brush,
                radius: 0.55,
                strength: 0.75,
                ..Default::default()
            };
            assert!(
                grid.apply_sculpt_brush(Vec3::Y * 1.2, Vec3::Y, &settings, Some(Vec3::X)) > 0,
                "Expected {:?} to modify voxels",
                brush
            );
        }
        assert!(!grid.extract_isosurface(0.0).faces.is_empty());
        let mut mesh = grid.extract_isosurface(0.0);
        grid.bake_cavity_clay_tint(&mut mesh, [0.85, 0.72, 0.62, 1.0], [0.32, 0.22, 0.16, 1.0], 0.85);
        assert!(mesh.vertices.iter().any(|(_, v)| v.color[0] < 0.85));
    }
}
