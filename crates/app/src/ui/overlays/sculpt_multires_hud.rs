//! Floating Multiresolution Level HUD for Digital Sculpting
//!
//! Provides real-time Catmull-Clark multi-resolution level tracking,
//! interactive level switching (Level 1..5), non-destructive level navigation
//! (`Ctrl+D` Subdivide, `D` Step Up, `Shift+D` Step Down), and polycount telemetry.

use graph_engine::NodeData;

use crate::state::AppState;

pub fn multires_subdivide(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Multires: Select a mesh node to subdivide");
        return;
    };

    let Some(node) = state.scene.nodes.get_mut(sel_id) else {
        return;
    };

    let NodeData::Mesh { base_mesh, .. } = &mut node.data else {
        return;
    };

    // Initialize baseline level if empty
    if state.sculpt_multires_levels.is_empty() {
        state.sculpt_multires_levels.push(base_mesh.clone());
        state.sculpt_multires_level = 1;
    }

    if state.sculpt_multires_levels.len() >= 5 {
        state.set_status_message("Multires: Maximum subdivision level (5) reached");
        return;
    }

    // Save current active edits to current level
    let cur_idx = state.sculpt_multires_level.saturating_sub(1);
    if cur_idx < state.sculpt_multires_levels.len() {
        state.sculpt_multires_levels[cur_idx] = base_mesh.clone();
    }

    let highest = state.sculpt_multires_levels.last().unwrap();
    match geo_kernel::subdivision::CatmullClarkModifier::subdivide_once(highest) {
        Ok(next_mesh) => {
            state.sculpt_multires_levels.push(next_mesh.clone());
            state.sculpt_multires_level = state.sculpt_multires_levels.len();
            *base_mesh = next_mesh;
            node.is_dirty = true;
            let v_cnt = base_mesh.vertices.len();
            let f_cnt = base_mesh.faces.len();
            state.set_status_message(format!(
                "Multires Subdivide: Level {} ({} verts, {} faces)",
                state.sculpt_multires_level, v_cnt, f_cnt
            ));
            state.sync_gpu_meshes();
            state.window.request_redraw();
        }
        Err(e) => {
            state.set_status_message(format!("Subdivision failed: {:?}", e));
        }
    }
}

pub fn multires_step_down(state: &mut AppState) {
    if state.sculpt_multires_levels.is_empty() || state.sculpt_multires_level <= 1 {
        return;
    }

    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    // Stash edits at current level
    let cur_idx = state.sculpt_multires_level - 1;
    if cur_idx < state.sculpt_multires_levels.len() {
        state.sculpt_multires_levels[cur_idx] = base_mesh.clone();
    }

    state.sculpt_multires_level -= 1;
    let target_idx = state.sculpt_multires_level - 1;
    *base_mesh = state.sculpt_multires_levels[target_idx].clone();
    node.is_dirty = true;

    let v_cnt = base_mesh.vertices.len();
    state.set_status_message(format!(
        "Multires Level: {}/{} ({} verts) [Shift+D]",
        state.sculpt_multires_level,
        state.sculpt_multires_levels.len(),
        v_cnt
    ));
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

pub fn multires_step_up(state: &mut AppState) {
    if state.sculpt_multires_levels.is_empty()
        || state.sculpt_multires_level >= state.sculpt_multires_levels.len()
    {
        return;
    }

    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    let cur_idx = state.sculpt_multires_level - 1;
    if cur_idx < state.sculpt_multires_levels.len() {
        state.sculpt_multires_levels[cur_idx] = base_mesh.clone();
    }

    state.sculpt_multires_level += 1;
    let target_idx = state.sculpt_multires_level - 1;
    *base_mesh = state.sculpt_multires_levels[target_idx].clone();
    node.is_dirty = true;

    let v_cnt = base_mesh.vertices.len();
    state.set_status_message(format!(
        "Multires Level: {}/{} ({} verts) [D]",
        state.sculpt_multires_level,
        state.sculpt_multires_levels.len(),
        v_cnt
    ));
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

pub fn multires_go_to_level(state: &mut AppState, target: usize) {
    if target == 0
        || target > state.sculpt_multires_levels.len()
        || target == state.sculpt_multires_level
    {
        return;
    }

    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    let cur_idx = state.sculpt_multires_level - 1;
    if cur_idx < state.sculpt_multires_levels.len() {
        state.sculpt_multires_levels[cur_idx] = base_mesh.clone();
    }

    state.sculpt_multires_level = target;
    let target_idx = target - 1;
    *base_mesh = state.sculpt_multires_levels[target_idx].clone();
    node.is_dirty = true;

    let v_cnt = base_mesh.vertices.len();
    state.set_status_message(format!(
        "Multires Level: {}/{} ({} verts)",
        state.sculpt_multires_level,
        state.sculpt_multires_levels.len(),
        v_cnt
    ));
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

pub fn render(state: &mut AppState) {
    let screen_w = state.surface_config.width as f32;
    let hud_pos = egui::pos2(screen_w - 235.0, 46.0);

    let cur_level = state.sculpt_multires_level.max(1);
    let max_level = state.sculpt_multires_levels.len().max(1);

    let mut action_subdivide = false;
    let mut action_step_down = false;
    let mut action_step_up = false;
    let mut action_go_level: Option<usize> = None;

    egui::Area::new(egui::Id::new("sculpt_multires_floating_hud"))
        .fixed_pos(hud_pos)
        .order(egui::Order::Foreground)
        .show(&state.egui_ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(18, 20, 26, 230))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_premultiplied(65, 70, 82, 200),
                ))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(215.0);
                    ui.vertical(|ui| {
                        // Title header
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("💎 MULTI-RES")
                                    .size(11.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(226, 115, 60)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}/{}", cur_level, max_level))
                                        .size(11.0)
                                        .monospace()
                                        .color(egui::Color32::from_rgb(180, 190, 210)),
                                );
                            });
                        });

                        ui.add_space(4.0);

                        // Level pips row
                        ui.horizontal(|ui| {
                            for lvl in 1..=5 {
                                let is_active = lvl == cur_level;
                                let is_available = lvl <= max_level;

                                let (bg_color, text_color) = if is_active {
                                    (
                                        egui::Color32::from_rgb(226, 115, 60),
                                        egui::Color32::WHITE,
                                    )
                                } else if is_available {
                                    (
                                        egui::Color32::from_rgba_premultiplied(45, 50, 62, 200),
                                        egui::Color32::from_rgb(200, 210, 225),
                                    )
                                } else {
                                    (
                                        egui::Color32::from_rgba_premultiplied(28, 30, 36, 140),
                                        egui::Color32::from_rgba_premultiplied(90, 95, 110, 140),
                                    )
                                };

                                let btn = egui::Button::new(
                                    egui::RichText::new(format!("{}", lvl))
                                        .size(11.0)
                                        .monospace()
                                        .color(text_color),
                                )
                                .fill(bg_color)
                                .rounding(egui::Rounding::same(4.0))
                                .min_size(egui::vec2(28.0, 20.0));

                                if ui.add_enabled(is_available, btn).on_hover_text(format!("Jump to Level {}", lvl)).clicked() {
                                    action_go_level = Some(lvl);
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // Navigation and Subdivide row
                        ui.horizontal(|ui| {
                            let step_down_enabled = cur_level > 1;
                            let down_btn = egui::Button::new(
                                egui::RichText::new("▼ Down (Shift+D)").size(10.0),
                            )
                            .min_size(egui::vec2(72.0, 18.0));
                            if ui
                                .add_enabled(step_down_enabled, down_btn)
                                .on_hover_text("Step down to coarser subdivision level (Shift+D)")
                                .clicked()
                            {
                                action_step_down = true;
                            }

                            let step_up_enabled = cur_level < max_level;
                            let up_btn = egui::Button::new(
                                egui::RichText::new("▲ Up (D)").size(10.0),
                            )
                            .min_size(egui::vec2(58.0, 18.0));
                            if ui
                                .add_enabled(step_up_enabled, up_btn)
                                .on_hover_text("Step up to finer subdivision level (D)")
                                .clicked()
                            {
                                action_step_up = true;
                            }

                            let sub_btn = egui::Button::new(
                                egui::RichText::new("+ Subdiv").size(10.0).strong().color(
                                    if max_level < 5 {
                                        egui::Color32::from_rgb(255, 140, 70)
                                    } else {
                                        egui::Color32::GRAY
                                    },
                                ),
                            )
                            .min_size(egui::vec2(60.0, 18.0));
                            if ui
                                .add_enabled(max_level < 5, sub_btn)
                                .on_hover_text("Catmull-Clark Subdivide to next level (Ctrl+D)")
                                .clicked()
                            {
                                action_subdivide = true;
                            }
                        });
                    });
                });
        });

    if action_subdivide {
        multires_subdivide(state);
    } else if action_step_down {
        multires_step_down(state);
    } else if action_step_up {
        multires_step_up(state);
    } else if let Some(lvl) = action_go_level {
        multires_go_to_level(state, lvl);
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::Primitives;

    #[test]
    fn test_multires_subdivide_catmull_clark_progression() {
        let base = Primitives::create_cube(1.0);
        assert_eq!(base.vertices.len(), 8);
        assert_eq!(base.faces.len(), 6);

        let lvl2 = geo_kernel::subdivision::CatmullClarkModifier::subdivide_once(&base).unwrap();
        assert_eq!(lvl2.vertices.len(), 26);
        assert_eq!(lvl2.faces.len(), 24);

        let lvl3 = geo_kernel::subdivision::CatmullClarkModifier::subdivide_once(&lvl2).unwrap();
        assert_eq!(lvl3.vertices.len(), 98);
        assert_eq!(lvl3.faces.len(), 96);
    }

    #[test]
    fn test_multires_level_clamping() {
        let mut levels = Vec::new();
        let cube = Primitives::create_cube(1.0);
        levels.push(cube.clone());
        let mut cur_level = 1;

        // Subdivide up to max level 5
        let mut current_mesh = cube;
        while levels.len() < 5 {
            current_mesh = geo_kernel::subdivision::CatmullClarkModifier::subdivide_once(&current_mesh).unwrap();
            levels.push(current_mesh.clone());
            cur_level = levels.len();
        }
        assert_eq!(levels.len(), 5);
        assert_eq!(cur_level, 5);

        // Step down
        cur_level = cur_level.saturating_sub(1);
        assert_eq!(cur_level, 4);

        // Step up
        cur_level = (cur_level + 1).min(levels.len());
        assert_eq!(cur_level, 5);
    }
}
