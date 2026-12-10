use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;

use super::{SculptBrush, SculptSettings};

impl Mesh {
    /// Apply a single brush step at `hit_point` with surface `hit_normal`.
    /// `motion_delta` is used by the `Grab` brush to translate vertices along the cursor stroke.
    pub fn apply_sculpt_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
        motion_delta: Option<Vec3>,
    ) -> usize {
        if settings.brush == SculptBrush::VdmStamp {
            let stamp = crate::stroke::VdmStamp::preset_horn(32);
            return self.apply_vdm_stamp(
                hit_point,
                hit_normal,
                settings.radius,
                settings.strength * 0.25,
                &stamp,
            );
        }

        if matches!(
            settings.brush,
            SculptBrush::Fairing
                | SculptBrush::Vortex
                | SculptBrush::Chisel
                | SculptBrush::Ridge
                | SculptBrush::Terrace
                | SculptBrush::Magnet
                | SculptBrush::Peaks
                | SculptBrush::Crumple
                | SculptBrush::PlanarFacet
                | SculptBrush::Wave
                | SculptBrush::Rake
                | SculptBrush::Spherize
                | SculptBrush::Scales
                | SculptBrush::Trench
                | SculptBrush::Chamfer
                | SculptBrush::Pore
        ) {
            return self.apply_surface_brush_step(hit_point, hit_normal, settings, motion_delta);
        }
        // Delegate advanced brush variants to sculpt_advanced.rs
        let is_advanced = matches!(
            settings.brush,
            SculptBrush::TrimDynamic
                | SculptBrush::TrimFlat
                | SculptBrush::GradientMask
                | SculptBrush::FloodFillMask
                | SculptBrush::Blob
                | SculptBrush::ElasticMove
                | SculptBrush::ClayStrips
                | SculptBrush::SlideRelax
                | SculptBrush::Twist
                | SculptBrush::Nudge
                | SculptBrush::Layer
                | SculptBrush::Thumb
                | SculptBrush::Fill
                | SculptBrush::MultiPlaneScrape
                | SculptBrush::DrawSharp
                | SculptBrush::DisplaceNoise
        );
        if is_advanced {
            let count = self.apply_advanced_brush_step(hit_point, hit_normal, settings, motion_delta);
            if count > 0 && settings.auto_smooth > 1e-4 && !matches!(
                settings.brush,
                SculptBrush::SlideRelax | SculptBrush::GradientMask | SculptBrush::FloodFillMask
            ) {
                let smooth_affected = self.gather_sculpt_affected(hit_point, hit_normal, settings);
                self.smooth_affected_region(&smooth_affected, (settings.auto_smooth * settings.strength).clamp(0.0, 1.0));
                self.update_normals_region(hit_point, settings.radius.max(1e-4) * 1.5);
            }
            return count;
        }

        let r = settings.radius.max(1e-4);
        let sign = if settings.invert { -1.0 } else { 1.0 };
        let str_mag = settings.strength;
        let affected = self.gather_sculpt_affected(hit_point, hit_normal, settings);

        if affected.is_empty() {
            return 0;
        }

        let count = affected.len();

        match settings.brush {
            SculptBrush::Draw => {
                let disp = hit_normal * (str_mag * sign * 0.1);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += disp * weight;
                    }
                }
            }
            SculptBrush::Inflate => {
                for &(vk, _, weight) in &affected {
                    let v_norm = self.vertices[vk].normal;
                    let disp = v_norm * (str_mag * sign * 0.1 * weight);
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += disp;
                    }
                }
            }
            SculptBrush::Smooth => {
                self.smooth_affected_region(&affected, str_mag);
            }
            SculptBrush::Flatten => {
                // Project vertices towards the tangent plane passing through hit_point with hit_normal
                let plane_point = hit_point;
                let plane_normal = hit_normal;

                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - plane_point).dot(plane_normal);
                        let alpha = (str_mag * weight).clamp(0.0, 1.0);
                        v.position -= plane_normal * (dist_to_plane * alpha);
                    }
                }
            }
            SculptBrush::Grab => {
                let drag = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += drag * weight;
                    }
                }
            }
            SculptBrush::Pinch => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let to_center = hit_point - v.position;
                        let disp = to_center * (str_mag * sign * 0.2 * weight);
                        v.position += disp;
                    }
                }
            }
            SculptBrush::Crease => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let norm_disp = -hit_normal * (str_mag * sign * 0.12 * weight);
                        let to_center = hit_point - v.position;
                        let lateral = to_center - hit_normal * to_center.dot(hit_normal);
                        let lateral_disp = lateral * (str_mag * 0.2 * weight * sign);
                        v.position += norm_disp + lateral_disp;
                    }
                }
            }
            SculptBrush::SnakeHook => {
                let drag = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let factor = weight * weight * (3.0 - 2.0 * weight);
                        v.position += drag * factor * (1.0 + str_mag * 0.5);
                    }
                }
            }
            SculptBrush::Clay => {
                let clay_offset = hit_normal * (str_mag * sign * 0.15);
                let plane_point = hit_point + clay_offset;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (plane_point - v.position).dot(hit_normal);
                        if (sign >= 0.0 && dist_to_plane > 0.0)
                            || (sign < 0.0 && dist_to_plane < 0.0)
                        {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position += hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::ClayBuildup => {
                let clay_offset = hit_normal * (str_mag * sign * 0.18);
                let plane_point = hit_point + clay_offset;
                for &(vk, dist, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (plane_point - v.position).dot(hit_normal);
                        if (sign >= 0.0 && dist_to_plane > 0.0)
                            || (sign < 0.0 && dist_to_plane < 0.0)
                        {
                            let profile = if dist / r < 0.65 {
                                1.0
                            } else {
                                (1.0 - (dist / r - 0.65) / 0.35).max(0.0)
                            };
                            let alpha = (str_mag * weight * profile).clamp(0.0, 1.0);
                            v.position += hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::Scrape => {
                let plane_point = hit_point;
                let plane_normal = hit_normal;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - plane_point).dot(plane_normal);
                        if dist_to_plane > 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= plane_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::Polish => {
                let mut target_positions: Vec<(VertexKey, Vec3)> = Vec::with_capacity(count);
                for &(vk, _, weight) in &affected {
                    let v = &self.vertices[vk];
                    let alignment = v.normal.dot(hit_normal).max(0.0);
                    let mut neighbor_sum = Vec3::ZERO;
                    let mut neighbor_count = 0;
                    for &he_key in &v.half_edges {
                        if let Some(he) = self.half_edges.get(he_key) {
                            if let Some(nv) = self.vertices.get(he.target) {
                                neighbor_sum += nv.position;
                                neighbor_count += 1;
                            }
                        }
                    }
                    if neighbor_count > 0 {
                        let avg_pos = neighbor_sum / neighbor_count as f32;
                        let alpha = (str_mag * weight * alignment).clamp(0.0, 1.0);
                        let smoothed = v.position * (1.0 - alpha) + avg_pos * alpha;
                        target_positions.push((vk, smoothed));
                    }
                }
                for (vk, smoothed) in target_positions {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position = smoothed;
                    }
                }
            }
            SculptBrush::Cloth => {
                let drag = motion_delta.unwrap_or(hit_normal * 0.1);
                let drag_dir = if drag.length_squared() > 1e-6 {
                    drag.normalize()
                } else {
                    Vec3::X
                };
                let ripple_axis = hit_normal.cross(drag_dir).normalize();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let phase = (v.position - hit_point).dot(drag_dir)
                            * (std::f32::consts::PI * 4.0 / r);
                        let wrinkle = hit_normal * (phase.sin() * str_mag * sign * 0.08 * weight);
                        let pinch = -ripple_axis * (phase.cos() * str_mag * 0.04 * weight);
                        v.position += wrinkle + pinch;
                    }
                }
            }
            SculptBrush::Mask => {
                let mask_delta = str_mag * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.sculpt_mask = (v.sculpt_mask + mask_delta * weight).clamp(0.0, 1.0);
                    }
                }
            }
            // Advanced and extended variants are handled by the early-return delegations above.
            _ => unreachable!(),
        }

        if settings.auto_smooth > 1e-4 && !matches!(settings.brush, SculptBrush::Smooth | SculptBrush::Mask) {
            self.smooth_affected_region(&affected, (settings.auto_smooth * str_mag).clamp(0.0, 1.0));
        }
        self.update_normals_region(hit_point, r * 1.5);
        count
    }

    /// Inverts the sculpt mask across all vertices (Blender Ctrl+I in Sculpt Mode).
    pub fn invert_sculpt_mask(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
        }
    }

    /// Clears the sculpt mask across all vertices (Blender Alt+M in Sculpt Mode).
    pub fn clear_sculpt_mask(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = 0.0;
        }
    }

    /// Smooths the sculpt mask across 1-ring neighbors for soft feathered boundaries.
    pub fn smooth_sculpt_mask(&mut self, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        let mut smoothed_masks: Vec<(VertexKey, f32)> = Vec::with_capacity(self.vertices.len());
        for (vk, v) in &self.vertices {
            let mut neighbor_sum = 0.0;
            let mut count = 0;
            for &he_key in &v.half_edges {
                if let Some(he) = self.half_edges.get(he_key) {
                    if let Some(nv) = self.vertices.get(he.target) {
                        neighbor_sum += nv.sculpt_mask;
                        count += 1;
                    }
                }
            }
            if count > 0 {
                let avg = neighbor_sum / count as f32;
                smoothed_masks.push((vk, v.sculpt_mask * (1.0 - f) + avg * f));
            }
        }
        for (vk, mask) in smoothed_masks {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = mask.clamp(0.0, 1.0);
            }
        }
    }

    /// Sets an individual vertex's sculpt mask weight.
    pub fn set_vertex_sculpt_mask(&mut self, vk: VertexKey, mask: f32) {
        if let Some(v) = self.vertices.get_mut(vk) {
            v.sculpt_mask = mask.clamp(0.0, 1.0);
        }
    }
}
