//! Shape Keys panel — full Blender-parity morph-target blending UI.
//!
//! Wraps the `SculptMorphTargetStack` already on `AppState` and exposes:
//!   • Relative / Absolute blend mode
//!   • Basis key row (always at top, weight locked to 1.0)
//!   • Per-key: weight slider, inline rename, duplicate, remove
//!   • Apply as Basis, Reset All, Mirror (flip X deltas), Add Empty / Capture

use egui::{Color32, RichText, ScrollArea, Slider, Ui};
use graph_engine::{NodeData, NodeId};

use crate::state::AppState;
use crate::types::ShapeKeyMode;
use crate::ui::actions::UiActions;

/// Draw the full Shape Keys inspector panel.
pub fn draw_shape_keys_panel(ui: &mut Ui, state: &mut AppState, _actions: &mut UiActions) {
    let sel = match state.selected_node {
        Some(id) => id,
        None => {
            ui.label("No object selected.");
            return;
        }
    };

    // ── Mode selector ─────────────────────────────────────────────────────────
    ui.horizontal(|ui| {
        ui.label("Mode:");
        if ui
            .selectable_label(state.shape_key_mode == ShapeKeyMode::Relative, "Relative")
            .clicked()
        {
            state.shape_key_mode = ShapeKeyMode::Relative;
        }
        if ui
            .selectable_label(state.shape_key_mode == ShapeKeyMode::Absolute, "Absolute")
            .clicked()
        {
            state.shape_key_mode = ShapeKeyMode::Absolute;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{} keys", state.morph_targets.len()))
                    .color(Color32::from_rgb(120, 130, 145))
                    .small(),
            );
        });
    });
    ui.separator();

    // ── Basis row (always visible, weight locked to 1.0) ──────────────────────
    egui::Frame::none()
        .fill(Color32::from_rgba_premultiplied(40, 55, 40, 255))
        .rounding(egui::Rounding::same(4.0))
        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Basis").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("1.000")
                            .color(Color32::from_rgb(100, 180, 100))
                            .monospace(),
                    );
                });
            });
        });
    ui.add_space(2.0);

    // ── Key list ──────────────────────────────────────────────────────────────
    let mut remove_id: Option<u64> = None;
    let mut duplicate_id: Option<u64> = None;
    let mut commit_rename: Option<(u64, String)> = None;

    ScrollArea::vertical()
        .max_height(240.0)
        .id_salt("shape_key_list")
        .show(ui, |ui| {
            let ids: Vec<u64> = state
                .morph_targets
                .targets()
                .iter()
                .map(|t| t.id)
                .collect();

            for id in ids {
                draw_key_row(ui, state, id, &mut remove_id, &mut duplicate_id, &mut commit_rename);
            }
        });

    // ── Apply deferred mutations ───────────────────────────────────────────────
    if let Some(rid) = remove_id {
        state.morph_targets.remove(rid);
    }
    if let Some(did) = duplicate_id {
        // Clone data out before the mutable record() call
        let (new_name, new_weight, new_positions) = {
            let src = state.morph_targets.targets().iter().find(|t| t.id == did);
            match src {
                Some(s) => (format!("{}.copy", s.name), s.weight, s.positions.clone()),
                None => return,
            }
        };
        let empty_mesh = geo_kernel::Mesh::new();
        let new_id = state.morph_targets.record(&new_name, &empty_mesh);
        if let Some(new_t) = state.morph_targets.get_mut(new_id) {
            new_t.positions = new_positions;
            new_t.weight = new_weight;
        }
    }
    if let Some((rid, new_name)) = commit_rename {
        if let Some(t) = state.morph_targets.get_mut(rid) {
            t.name = new_name;
        }
        state.shape_key_rename = None;
    }

    ui.separator();

    // ── Action buttons ────────────────────────────────────────────────────────
    ui.horizontal_wrapped(|ui| {
        if ui.button("+ Add Empty").clicked() {
            let n = state.morph_targets.len() + 1;
            let name = format!("Key {n}");
            let empty = geo_kernel::Mesh::new();
            state.morph_targets.record(&name, &empty);
        }

        let has_mesh = state
            .scene
            .nodes
            .get(sel)
            .map(|n| matches!(n.data, NodeData::Mesh { .. }))
            .unwrap_or(false);
        if ui
            .add_enabled(has_mesh, egui::Button::new("Capture from Mesh"))
            .on_hover_text("Snapshot the current mesh vertex positions into a new shape key")
            .clicked()
        {
            let mesh_clone = state.scene.nodes.get(sel).and_then(|n| {
                if let NodeData::Mesh { ref base_mesh, .. } = n.data {
                    Some(base_mesh.clone())
                } else {
                    None
                }
            });
            if let Some(mesh) = mesh_clone {
                let n = state.morph_targets.len() + 1;
                let name = format!("Key {n}");
                state.morph_targets.record(&name, &mesh);
            }
        }

        if ui
            .button("Mirror")
            .on_hover_text("Flip X-axis deltas of the active key (creates mirror effect)")
            .clicked()
        {
            mirror_active_key(state);
        }

        if ui
            .add_enabled(has_mesh, egui::Button::new("Apply as Basis"))
            .on_hover_text("Bake all weighted shape keys into the mesh, then reset all weights")
            .clicked()
        {
            apply_as_basis(state, sel);
        }

        if ui
            .button("Reset All")
            .on_hover_text("Set all shape key weights to 0.0")
            .clicked()
        {
            for t in state.morph_targets.targets_mut() {
                t.weight = 0.0;
            }
        }
    });
}

// ── Per-row helper ────────────────────────────────────────────────────────────

fn draw_key_row(
    ui: &mut Ui,
    state: &mut AppState,
    id: u64,
    remove_id: &mut Option<u64>,
    duplicate_id: &mut Option<u64>,
    commit_rename: &mut Option<(u64, String)>,
) {
    let is_renaming = state
        .shape_key_rename
        .as_ref()
        .map(|(rid, _)| *rid == id)
        .unwrap_or(false);

    let name = {
        let t = state.morph_targets.targets().iter().find(|t| t.id == id);
        match t {
            Some(t) => t.name.clone(),
            None => return,
        }
    };

    egui::Frame::none()
        .fill(Color32::from_rgba_premultiplied(32, 36, 44, 255))
        .rounding(egui::Rounding::same(4.0))
        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Inline rename or static label
                if is_renaming {
                    if let Some((_, ref mut buf)) = state.shape_key_rename {
                        let resp = ui.text_edit_singleline(buf);
                        if resp.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let committed = buf.clone();
                            *commit_rename = Some((id, committed));
                        }
                    }
                } else {
                    let lbl = ui.label(RichText::new(&name).strong());
                    if lbl.double_clicked() {
                        state.shape_key_rename = Some((id, name.clone()));
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").on_hover_text("Remove this key").clicked() {
                        *remove_id = Some(id);
                    }
                    if ui.small_button("⧉").on_hover_text("Duplicate this key").clicked() {
                        *duplicate_id = Some(id);
                    }
                });
            });

            // Weight slider
            if let Some(t) = state.morph_targets.get_mut(id) {
                ui.add(
                    Slider::new(&mut t.weight, 0.0_f32..=1.0_f32)
                        .text("Weight")
                        .fixed_decimals(3),
                );
            }
        });
    ui.add_space(2.0);
}

// ── Operations ────────────────────────────────────────────────────────────────

fn mirror_active_key(state: &mut AppState) {
    let active_id = match state.morph_targets.active_id {
        Some(id) => id,
        None => match state.morph_targets.targets().first() {
            Some(t) => t.id,
            None => return,
        },
    };
    if let Some(t) = state.morph_targets.get_mut(active_id) {
        for pos in t.positions.values_mut() {
            pos.x = -pos.x;
        }
    }
}

fn apply_as_basis(state: &mut AppState, sel: NodeId) {
    // Clone the stack so both &self (apply_to_mesh) and &mut Mesh can coexist
    let stack_snapshot = state.morph_targets.clone();
    if let Some(node) = state.scene.nodes.get_mut(sel) {
        if let NodeData::Mesh { ref mut base_mesh, .. } = node.data {
            stack_snapshot.apply_to_mesh(base_mesh);
        }
    }
    for t in state.morph_targets.targets_mut() {
        t.weight = 0.0;
    }
}
