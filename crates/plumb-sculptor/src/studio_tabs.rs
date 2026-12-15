//! Sculpt Layers, Morph Targets, Masking & PolyPaint Studio Tabs for Plumb Sculptor.

use app::commands::SculptStrokeCommand;
use app::state::AppState;
use core_math::Vec3;
use geo_kernel::{
    Mesh, PolypaintCurvatureSettings, SculptLayerBlendMode,
};
use graph_engine::NodeData;

fn with_selected_mesh_undoable<F: FnOnce(&mut Mesh)>(state: &mut AppState, op_name: &str, f: F) {
    if let Some(id) = state.selected_node {
        let mut old_snap = None;
        let mut new_snap = None;
        if let Some(NodeData::Mesh { base_mesh, .. }) =
            state.scene.nodes.get_mut(id).map(|n| &mut n.data)
        {
            old_snap = Some(base_mesh.clone());
            f(base_mesh);
            base_mesh.update_normals();
            new_snap = Some(base_mesh.clone());
        }
        if let (Some(old_m), Some(new_m)) = (old_snap, new_snap) {
            let cmd = Box::new(SculptStrokeCommand {
                node_id: id,
                brush_name: op_name.to_string(),
                old_mesh: old_m,
                new_mesh: new_m,
            });
            state.execute_command(cmd);
            state.sync_gpu_meshes();
        }
    }
}

/// Symmetrize, Mesh Repair & Multiresolution tools embedded in the Topology Studio tab.
pub fn draw_topology_tools(state: &mut AppState, ui: &mut egui::Ui) {
    ui.separator();
    ui.label(egui::RichText::new("Multiresolution Subdivision").strong());
    ui.label(
        egui::RichText::new(format!(
            "Level: {} / {}",
            state.sculpt_multires_level.max(1),
            state.sculpt_multires_levels.len().max(1)
        ))
        .small(),
    );
    ui.horizontal(|ui| {
        if ui.button("Subdivide +").clicked() {
            crate::overlays::sculpt_multires_hud::multires_subdivide(state);
        }
        if ui.button("Down -").clicked() {
            crate::overlays::sculpt_multires_hud::multires_step_down(state);
        }
        if ui.button("Up +").clicked() {
            crate::overlays::sculpt_multires_hud::multires_step_up(state);
        }
    });

    ui.separator();
    ui.label(egui::RichText::new("Symmetrize Clay").strong());
    ui.horizontal_wrapped(|ui| {
        for (lbl, axis) in [
            ("+X -> -X", Vec3::X),
            ("-X -> +X", -Vec3::X),
            ("+Y -> -Y", Vec3::Y),
            ("+Z -> -Z", Vec3::Z),
        ] {
            if ui.button(lbl).clicked() {
                with_selected_mesh_undoable(state, &format!("Symmetrize {}", lbl), |mesh| {
                    let _ = mesh.symmetrize_plane(Vec3::ZERO, axis);
                });
            }
        }
    });

    ui.separator();
    ui.label(egui::RichText::new("Clay Decimation").strong());
    ui.horizontal(|ui| {
        if ui.button("Decimate 50%").clicked() {
            with_selected_mesh_undoable(state, "Decimate 50%", |mesh| {
                if let Ok(dec) = mesh.decimate(0.5) {
                    *mesh = dec;
                }
            });
        }
        if ui.button("Decimate 25%").clicked() {
            with_selected_mesh_undoable(state, "Decimate 25%", |mesh| {
                if let Ok(dec) = mesh.decimate(0.25) {
                    *mesh = dec;
                }
            });
        }
    });

    ui.separator();
    ui.label(egui::RichText::new("Flow-Aligned Auto-Retopo & Painter").strong());
    ui.horizontal_wrapped(|ui| {
        if ui.button("QuadFlow 1.5k").clicked() {
            crate::painter_bridge::run_quadflow_auto_retopo(state, 1500);
        }
        if ui.button("QuadFlow 4k").clicked() {
            crate::painter_bridge::run_quadflow_auto_retopo(state, 4000);
        }
        if ui.button("Send → Painter").clicked() {
            crate::painter_bridge::send_sculpt_to_painter(state, None);
        }
        if ui.button("Retopo + Send → Painter").clicked() {
            crate::painter_bridge::send_sculpt_to_painter(state, Some(2000));
        }
    });

    ui.separator();
    ui.label(egui::RichText::new("Mesh Cleanup & Repair").strong());
    if ui.button("Repair & Fill Holes").clicked() {
        let mut summary = String::new();
        with_selected_mesh_undoable(state, "Repair Clay", |mesh| {
            let report = mesh.repair_all(1e-6);
            summary = format!(
                "Repaired clay: {} isolated verts, {} dup faces, {} zero-area faces removed",
                report.isolated_vertices_removed,
                report.duplicate_faces_removed,
                report.zero_area_faces_removed
            );
        });
        if !summary.is_empty() {
            state.set_status_message(summary);
        }
    }
}

fn with_selected_mesh<F: FnOnce(&mut Mesh)>(state: &mut AppState, f: F) {
    if let Some(id) = state.selected_node {
        let mut modified = false;
        if let Some(NodeData::Mesh { base_mesh, .. }) =
            state.scene.nodes.get_mut(id).map(|n| &mut n.data)
        {
            f(base_mesh);
            base_mesh.update_normals();
            modified = true;
        }
        if modified {
            state.scene.mark_dirty(id);
            state.sync_gpu_meshes();
        }
    }
}

/// Sculpt Layers & Morph Targets Studio tab.
pub fn draw_tab_layers_morph(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Sculpt Layers").strong());
    ui.horizontal(|ui| {
        if ui.button("+ Add Layer").clicked() {
            let idx = state.sculpt_layers.len() + 1;
            state.sculpt_layers.add_layer(&format!("Layer {}", idx));
        }
        if ui.button("Flatten All").clicked() && !state.sculpt_layers.is_empty() {
            let mut layers = std::mem::take(&mut state.sculpt_layers);
            with_selected_mesh(state, |mesh| {
                mesh.flatten_sculpt_layers(&mut layers);
            });
            state.sculpt_layers = layers;
        }
    });

    if state.sculpt_layers.is_empty() {
        ui.label(egui::RichText::new("No sculpt layers yet. Add a layer to sculpt non-destructively.").small().weak());
    } else {
        let active_id = state.sculpt_layers.active_layer_id();
        let mut select_id = None;
        let mut remove_id = None;
        for layer in state.sculpt_layers.layers_mut() {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    let is_active = active_id == Some(layer.id);
                    if ui.selectable_label(is_active, &layer.name).clicked() {
                        select_id = Some(layer.id);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("X").clicked() {
                            remove_id = Some(layer.id);
                        }
                        ui.checkbox(&mut layer.is_muted, "Mute");
                        ui.checkbox(&mut layer.is_solo, "Solo");
                    });
                });
                ui.add(egui::Slider::new(&mut layer.opacity, -1.0..=2.0).text("Opacity"));
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut layer.blend_mode, SculptLayerBlendMode::Additive, "Add");
                    ui.selectable_value(&mut layer.blend_mode, SculptLayerBlendMode::Subtractive, "Sub");
                    ui.selectable_value(&mut layer.blend_mode, SculptLayerBlendMode::Multiply, "Mul");
                    ui.selectable_value(&mut layer.blend_mode, SculptLayerBlendMode::Replace, "Rep");
                });
            });
        }
        if let Some(id) = select_id {
            state.sculpt_layers.set_active_layer_id(id);
        }
        if let Some(id) = remove_id {
            state.sculpt_layers.remove_layer(id);
        }
    }

    ui.separator();
    ui.label(egui::RichText::new("Morph Targets").strong());
    if ui.button("Snapshot Current Clay").clicked() {
        if let Some(id) = state.selected_node {
            if let Some(NodeData::Mesh { base_mesh, .. }) =
                state.scene.nodes.get(id).map(|n| &n.data)
            {
                let idx = state.morph_targets.len() + 1;
                state.morph_targets.record(&format!("Morph {}", idx), base_mesh);
            }
        }
    }

    let mut blend_req: Option<(usize, f32)> = None;
    let mut remove_morph: Option<u64> = None;
    for (idx, target) in state.morph_targets.targets().iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(&target.name);
            if ui.small_button("50%").clicked() {
                blend_req = Some((idx, 0.5));
            }
            if ui.small_button("100%").clicked() {
                blend_req = Some((idx, 1.0));
            }
            if ui.small_button("X").clicked() {
                remove_morph = Some(target.id);
            }
        });
    }
    if let Some((idx, factor)) = blend_req {
        if let Some(target) = state.morph_targets.targets().get(idx).cloned() {
            with_selected_mesh(state, |mesh| {
                mesh.blend_to_morph_target(&target, factor);
            });
        }
    }
    if let Some(id) = remove_morph {
        state.morph_targets.remove(id);
    }
}

/// Masking Toolkit & PolyPaint Studio tab.
pub fn draw_tab_mask_paint(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Masking Toolkit").strong());
    ui.horizontal_wrapped(|ui| {
        if ui.button("Invert").clicked() {
            with_selected_mesh(state, |m| m.invert_sculpt_mask());
        }
        if ui.button("Clear").clicked() {
            with_selected_mesh(state, |m| m.clear_sculpt_mask());
        }
        if ui.button("Smooth").clicked() {
            with_selected_mesh(state, |m| m.smooth_sculpt_mask(0.5));
        }
        if ui.button("Blur").clicked() {
            with_selected_mesh(state, |m| m.blur_sculpt_mask(2));
        }
        if ui.button("Grow").clicked() {
            with_selected_mesh(state, |m| m.grow_sculpt_mask(0.5));
        }
        if ui.button("Shrink").clicked() {
            with_selected_mesh(state, |m| m.shrink_sculpt_mask(0.5));
        }
        if ui.button("Cavity").clicked() {
            with_selected_mesh(state, |m| m.mask_from_cavity(0.75));
        }
        if ui.button("Convexity").clicked() {
            with_selected_mesh(state, |m| m.mask_from_convexity(0.75));
        }
        if ui.button("Sharpen").clicked() {
            with_selected_mesh(state, |m| m.threshold_sculpt_mask(0.5));
        }
    });

    ui.separator();
    ui.label(egui::RichText::new("PolyPaint Studio").strong());
    ui.checkbox(&mut state.polypaint_active, "Enable PolyPaint Brush");
    ui.horizontal(|ui| {
        ui.label("Color:");
        ui.color_edit_button_rgba_unmultiplied(&mut state.polypaint_settings.color);
    });
    ui.add(egui::Slider::new(&mut state.polypaint_settings.radius, 0.05..=2.5).text("Paint Radius"));
    ui.add(egui::Slider::new(&mut state.polypaint_settings.strength, 0.05..=1.0).text("Opacity"));
    ui.horizontal_wrapped(|ui| {
        let color = state.polypaint_settings.color;
        if ui.button("Fill Clay Color").clicked() {
            with_selected_mesh(state, |m| m.fill_polypaint(color));
        }
        if ui.button("Bake Curvature").clicked() {
            with_selected_mesh(state, |m| {
                m.bake_polypaint_from_curvature(&PolypaintCurvatureSettings::default());
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use geo_kernel::{
        PolypaintCurvatureSettings, Primitives, SculptLayerStack, SculptMorphTargetStack,
    };

    #[test]
    fn test_layers_morph_mask_and_polypaint_workflow() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 12, 12);
        let mut layers = SculptLayerStack::new();
        let l1 = layers.add_layer("Sculpt Detail");
        assert!(layers.set_active_layer_id(l1));
        mesh.flatten_sculpt_layers(&mut layers);
        assert_eq!(layers.len(), 1);

        let mut morphs = SculptMorphTargetStack::new();
        morphs.record("Base", &mesh);
        let target = morphs.targets()[0].clone();
        mesh.blend_to_morph_target(&target, 0.5);

        mesh.mask_from_cavity(0.75);
        mesh.grow_sculpt_mask(0.5);
        mesh.invert_sculpt_mask();
        mesh.clear_sculpt_mask();

        mesh.bake_polypaint_from_curvature(&PolypaintCurvatureSettings::default());
        assert!(mesh.vertices.iter().all(|(_, v)| v.color[3] >= 0.0));
    }

    #[test]
    fn test_symmetrize_repair_and_live_polypaint_stroke() {
        let mut mesh = Primitives::create_uv_sphere(1.0, 10, 10);
        assert!(mesh.symmetrize_plane(core_math::Vec3::ZERO, core_math::Vec3::X).is_ok());
        let _report = mesh.repair_all(1e-6);
        let paint = geo_kernel::PolyPaintSettings::default();
        assert!(mesh.apply_polypaint_stroke(core_math::Vec3::Y, &paint) > 0);
    }
}
