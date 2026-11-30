use crate::state::AppState;
use crate::types::*;
use core_math::Vec3;
use graph_engine::NodeData;
use winit::dpi::PhysicalPosition;

pub fn handle_painting_cursor_moved(state: &mut AppState, position: PhysicalPosition<f64>) -> bool {
    if state.interaction_mode != InteractionMode::WeightPaint
        && state.interaction_mode != InteractionMode::VertexPaint
        && state.interaction_mode != InteractionMode::TexturePaint
        && state.interaction_mode != InteractionMode::Sculpt
    {
        return false;
    }

    let ray = state.get_screen_ray(position.x, position.y);
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                    state.last_sculpt_hit = Some((hit.point, hit.normal));
                } else {
                    state.last_sculpt_hit = None;
                }
            }
        }
    }

    if state.interaction_mode == InteractionMode::WeightPaint {
        if state.weight_paint_tool == WeightPaintTool::LinearGradient
            && state.weight_gradient_start.is_some()
        {
            let ray = state.get_screen_ray(position.x, position.y);
            let mut hit_found = false;
            if let Some(sel_id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                            state.weight_gradient_end = Some(hit.point);
                            hit_found = true;
                        }
                    }
                }
            }
            if !hit_found {
                if let Some(start) = state.weight_gradient_start {
                    let cam_fwd =
                        (state.camera.target - state.camera.eye_position()).normalize_or_zero();
                    let denom = ray.direction.dot(cam_fwd);
                    if denom.abs() > 1e-4 {
                        let t = (start - ray.origin).dot(cam_fwd) / denom;
                        if t > 0.0 {
                            state.weight_gradient_end = Some(ray.origin + ray.direction * t);
                        }
                    }
                }
            }
        } else if state.is_weight_painting {
            state.weight_paint_step(position.x, position.y);
        }
    } else if state.interaction_mode == InteractionMode::VertexPaint && state.is_vertex_painting {
        state.vertex_paint_step(position.x, position.y);
    } else if state.interaction_mode == InteractionMode::TexturePaint && state.is_texture_painting {
        state.texture_paint_step(position.x, position.y);
    } else if state.interaction_mode == InteractionMode::Sculpt {
        if state.is_sculpting {
            let motion_delta = state.last_mouse_pos.map(|(lx, ly)| {
                let dx = (position.x - lx) as f32;
                let dy = (position.y - ly) as f32;
                let cam_right = (state.camera.target - state.camera.eye_position())
                    .cross(Vec3::Y)
                    .normalize_or_zero();
                let cam_up = Vec3::Y;
                (cam_right * dx - cam_up * dy) * 0.005
            });
            state.sculpt_step(position.x, position.y, motion_delta);
            state.sync_gpu_meshes();
        }
    }

    state.last_mouse_pos = Some((position.x, position.y));
    state.window.request_redraw();
    true
}

impl AppState {
    pub fn sculpt_step(&mut self, x: f64, y: f64, motion_delta: Option<Vec3>) {
        let stencil_mult = if self.sculpt_stencil_enabled {
            crate::ui::overlays::sculpt_stencil_overlay::evaluate_stencil(
                self,
                x as f32,
                y as f32,
            )
        } else {
            1.0
        };
        if stencil_mult < 1e-4 {
            return;
        }

        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));

                        let (effective_world_pt, has_leash_moved) = if self.sculpt_lazy_mouse.enabled {
                            let was_none = self.sculpt_lazy_mouse.current_pos.is_none();
                            let (pt, dir) = self.sculpt_lazy_mouse.update(hit.point);
                            (pt, was_none || dir.length_squared() > 1e-6)
                        } else {
                            (hit.point, true)
                        };

                        if !has_leash_moved {
                            return;
                        }

                        let local_hit_point = inv_mat.transform_point3(effective_world_pt);
                        let local_hit_normal = inv_mat.transform_vector3(hit.normal).normalize();
                        let local_motion_delta = motion_delta.map(|m| inv_mat.transform_vector3(m));

                        let mut active_settings = self.sculpt_settings;
                        active_settings.strength *= stencil_mult;

                        if self.dyntopo.enabled {
                            let _ = base_mesh.apply_dyntopo_sculpt(
                                local_hit_point,
                                local_hit_normal,
                                &active_settings,
                                &self.dyntopo,
                                local_motion_delta,
                            );
                        } else {
                            base_mesh.apply_sculpt_brush(
                                local_hit_point,
                                local_hit_normal,
                                &active_settings,
                                local_motion_delta,
                            );
                        }

                        if self.sculpt_symmetry_x {
                            let sym_hit =
                                Vec3::new(-local_hit_point.x, local_hit_point.y, local_hit_point.z);
                            let sym_norm = Vec3::new(
                                -local_hit_normal.x,
                                local_hit_normal.y,
                                local_hit_normal.z,
                            );
                            let sym_motion = local_motion_delta.map(|m| Vec3::new(-m.x, m.y, m.z));
                            if self.dyntopo.enabled {
                                let _ = base_mesh.apply_dyntopo_sculpt(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    &self.dyntopo,
                                    sym_motion,
                                );
                            } else {
                                base_mesh.apply_sculpt_brush(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    sym_motion,
                                );
                            }
                        }
                        if self.sculpt_symmetry_y {
                            let sym_hit =
                                Vec3::new(local_hit_point.x, -local_hit_point.y, local_hit_point.z);
                            let sym_norm = Vec3::new(
                                local_hit_normal.x,
                                -local_hit_normal.y,
                                local_hit_normal.z,
                            );
                            let sym_motion = local_motion_delta.map(|m| Vec3::new(m.x, -m.y, m.z));
                            if self.dyntopo.enabled {
                                let _ = base_mesh.apply_dyntopo_sculpt(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    &self.dyntopo,
                                    sym_motion,
                                );
                            } else {
                                base_mesh.apply_sculpt_brush(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    sym_motion,
                                );
                            }
                        }
                        if self.sculpt_symmetry_z {
                            let sym_hit =
                                Vec3::new(local_hit_point.x, local_hit_point.y, -local_hit_point.z);
                            let sym_norm = Vec3::new(
                                local_hit_normal.x,
                                local_hit_normal.y,
                                -local_hit_normal.z,
                            );
                            let sym_motion = local_motion_delta.map(|m| Vec3::new(m.x, m.y, -m.z));
                            if self.dyntopo.enabled {
                                let _ = base_mesh.apply_dyntopo_sculpt(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    &self.dyntopo,
                                    sym_motion,
                                );
                            } else {
                                base_mesh.apply_sculpt_brush(
                                    sym_hit,
                                    sym_norm,
                                    &self.sculpt_settings,
                                    sym_motion,
                                );
                            }
                        }
                        if self.radial_symmetry.enabled && self.radial_symmetry.count > 1 {
                            let radial_hits = self
                                .radial_symmetry
                                .transform_hit(local_hit_point, local_hit_normal);
                            for (rad_point, rad_norm) in radial_hits.into_iter().skip(1) {
                                if self.dyntopo.enabled {
                                    let _ = base_mesh.apply_dyntopo_sculpt(
                                        rad_point,
                                        rad_norm,
                                        &self.sculpt_settings,
                                        &self.dyntopo,
                                        local_motion_delta,
                                    );
                                } else {
                                    base_mesh.apply_sculpt_brush(
                                        rad_point,
                                        rad_norm,
                                        &self.sculpt_settings,
                                        local_motion_delta,
                                    );
                                }
                            }
                        }
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }

    pub fn weight_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        if self.active_vertex_group.is_none() {
                            if let Some(first_vg) = base_mesh.vertex_groups.first() {
                                self.active_vertex_group = Some(first_vg.name.clone());
                            } else {
                                let idx = base_mesh.add_vertex_group("Group.001");
                                self.active_vertex_group =
                                    Some(base_mesh.vertex_groups[idx].name.clone());
                            }
                        }

                        if self.weight_paint_tool == crate::types::WeightPaintTool::NormalizeBrush {
                            base_mesh.apply_normalize_weight_brush(
                                local_hit_point,
                                self.weight_brush_radius,
                                self.weight_brush_strength,
                                self.weight_brush_falloff,
                            );
                            self.scene.mark_dirty(sel_id);
                        } else if let Some(ref group_name) = self.active_vertex_group {
                            base_mesh.apply_weight_brush(
                                group_name,
                                local_hit_point,
                                self.weight_brush_target,
                                self.weight_brush_radius,
                                self.weight_brush_strength,
                                self.weight_brush_falloff,
                            );
                            self.scene.mark_dirty(sel_id);
                        }
                    }
                }
            }
        }
    }

    pub fn vertex_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        base_mesh.apply_color_brush(
                            local_hit_point,
                            self.vertex_paint_color,
                            self.vertex_paint_radius,
                            self.vertex_paint_strength,
                            self.vertex_paint_falloff,
                        );
                        *cached_render_mesh = None;
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }

    pub fn texture_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        let tex = self.paint_textures.entry(sel_id).or_insert_with(|| {
                            geo_kernel::PaintTexture::new(1024, 1024, [220, 220, 220, 255])
                        });

                        base_mesh.paint_texture_3d(local_hit_point, &self.texture_paint_brush, tex);
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }
}
