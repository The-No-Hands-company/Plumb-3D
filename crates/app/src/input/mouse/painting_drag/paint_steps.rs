use crate::state::AppState;
use graph_engine::NodeData;


impl AppState {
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

                        let mut brush = self.texture_paint_brush.clone();
                        if self.stylus_pressure_active {
                            let p = self.stylus_pressure.clamp(0.05, 1.0);
                            brush.strength = (brush.strength * p).clamp(0.01, 1.0);
                            brush.radius = (brush.radius * (0.35 + 0.65 * p)).max(0.01);
                        }
                        base_mesh.paint_texture_3d(local_hit_point, &brush, tex);
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }
}
