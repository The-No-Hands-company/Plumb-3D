//! Face Sets (Polygroups) Visualizer & Topological Isolation Overlay
//!
//! Renders vibrant topological polygroup color coding across the 3D clay canvas (Shift+F),
//! enables instant conversion of painted masks to new FaceSets (Ctrl+W), and provides
//! mask clearing (Alt+M).

use graph_engine::NodeData;

use crate::state::AppState;

pub fn create_faceset_from_mask(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("FaceSets: Select a mesh node first");
        return;
    };

    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    let mut masked_faces = Vec::new();
    for (fk, _) in &base_mesh.faces {
        let vks = base_mesh.face_vertices(fk);
        let has_mask = vks.iter().any(|&vk| base_mesh.vertices[vk].sculpt_mask > 0.25);
        if has_mask {
            masked_faces.push(fk);
        }
    }

    if masked_faces.is_empty() {
        state.set_status_message("FaceSets: Paint a mask on the model before pressing Ctrl+W");
        return;
    }

    let count = state.face_sets.sets.len() + 1;
    let name = format!("FaceSet {}", count);
    let set_id = state.face_sets.create_set(&name, None);
    state.face_sets.assign_faces(masked_faces.clone(), set_id);

    // Clear mask on assigned vertices
    for fk in &masked_faces {
        for vk in base_mesh.face_vertices(*fk) {
            if let Some(v) = base_mesh.vertices.get_mut(vk) {
                v.sculpt_mask = 0.0;
            }
        }
    }

    state.sculpt_show_facesets = true;
    state.set_status_message(format!(
        "Created FaceSet '{}' with {} faces [Ctrl+W]",
        name,
        masked_faces.len()
    ));
    state.window.request_redraw();
}

pub fn clear_mask(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &mut node.data else { return };

    let mut cleared = 0;
    for (_, v) in &mut base_mesh.vertices {
        if v.sculpt_mask > 0.0 {
            v.sculpt_mask = 0.0;
            cleared += 1;
        }
    }

    state.set_status_message(format!("Cleared sculpt mask on {} vertices [Alt+M]", cleared));
    state.window.request_redraw();
}

pub fn render(state: &mut AppState) {
    if !state.sculpt_show_facesets {
        return;
    }

    let Some(sel_id) = state.selected_node else { return };
    let Some(node) = state.scene.nodes.get(sel_id) else { return };
    let NodeData::Mesh { base_mesh, .. } = &node.data else { return };

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    let world_mat = node.world_matrix;

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("sculpt_facesets_viewport_overlay"),
    ));

    // Render Face Sets colored overlay for faces belonging to registered sets
    for (fk, _) in &base_mesh.faces {
        if let Some(set_id) = state.face_sets.get_face_set(fk) {
            if let Some(face_set) = state.face_sets.sets.iter().find(|s| s.id == set_id) {
                if !face_set.is_visible {
                    continue;
                }
                let vks = base_mesh.face_vertices(fk);
                if vks.len() < 3 {
                    continue;
                }

                let mut screen_points = Vec::with_capacity(vks.len());
                let mut all_valid = true;
                for vk in vks {
                    let world_pos = world_mat.transform_point3(base_mesh.vertices[vk].position);
                    if let Some(screen_p) = state.camera.world_to_screen(world_pos, width, height) {
                        screen_points.push(egui::pos2(screen_p.x, screen_p.y));
                    } else {
                        all_valid = false;
                        break;
                    }
                }

                if all_valid && screen_points.len() >= 3 {
                    let c = face_set.color;
                    let fill_col = egui::Color32::from_rgba_premultiplied(
                        (c[0] * 255.0) as u8,
                        (c[1] * 255.0) as u8,
                        (c[2] * 255.0) as u8,
                        70,
                    );
                    let stroke_col = egui::Color32::from_rgba_premultiplied(
                        (c[0] * 255.0) as u8,
                        (c[1] * 255.0) as u8,
                        (c[2] * 255.0) as u8,
                        160,
                    );
                    painter.add(egui::Shape::convex_polygon(
                        screen_points,
                        fill_col,
                        egui::Stroke::new(1.0_f32, stroke_col),
                    ));
                }
            }
        }
    }

    // Top-right status badge
    let badge_pos = egui::pos2(width - 340.0, 48.0);
    painter.text(
        badge_pos,
        egui::Align2::LEFT_CENTER,
        "🎨 FACE SETS [ON] (Shift+F)",
        egui::FontId::monospace(10.5),
        egui::Color32::from_rgb(140, 225, 255),
    );
}

#[cfg(test)]
mod tests {
    use geo_kernel::FaceSetRegistry;

    #[test]
    fn test_facesets_registry_isolation() {
        let mut reg = FaceSetRegistry::new();
        let s1 = reg.create_set("Head", None);
        let _s2 = reg.create_set("Torso", None);

        assert_eq!(reg.sets.len(), 2);
        assert!(reg.sets[0].is_visible);
        assert!(reg.sets[1].is_visible);

        reg.isolate_set(s1);
        assert!(reg.sets[0].is_visible);
        assert!(!reg.sets[1].is_visible);

        reg.show_all();
        assert!(reg.sets[0].is_visible);
        assert!(reg.sets[1].is_visible);
    }
}
