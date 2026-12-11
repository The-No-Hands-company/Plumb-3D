use graph_engine::{LightType, NodeData, NodeId, SceneGraph};

use crate::state::AppState;
use crate::ui::actions::UiActions;

pub fn draw_outliner(state: &mut AppState, actions: &mut UiActions) {
    if !state.show_outliner {
        return;
    }

    let egui_ctx = state.egui_ctx.clone();
    let side = match state.outliner_side {
        crate::types::PanelSide::Left => egui::panel::Side::Left,
        crate::types::PanelSide::Right => egui::panel::Side::Right,
    };
    egui::SidePanel::new(side, "outliner_panel")
        .resizable(true)
        .default_width(220.0)
        .min_width(190.0)
        .show(&egui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Scene Outliner");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("<")
                        .on_hover_text("Collapse Outliner")
                        .clicked()
                    {
                        state.show_outliner = false;
                    }
                });
            });
            ui.separator();
            draw_outliner_inner(state, actions, ui);
        });
}

pub fn draw_outliner_inner(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if ui
            .selectable_label(state.outliner_tab == 0, "Scene Tree")
            .clicked()
        {
            state.outliner_tab = 0;
        }
        let history_title = format!("Action History ({})", state.history.undo_count());
        if ui
            .selectable_label(state.outliner_tab == 1, history_title)
            .clicked()
        {
            state.outliner_tab = 1;
        }
    });
    ui.separator();

    if state.outliner_tab == 1 {
        crate::ui::history_panel::draw_history_inner(state, ui);
        return;
    }

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.outliner_filter).hint_text("Search outliner..."),
        );
        if !state.outliner_filter.is_empty() && ui.small_button("X").clicked() {
            state.outliner_filter.clear();
        }
    });
    ui.horizontal(|ui| {
        if ui.button("+ Group / Folder").clicked() {
            actions.spawn_group = true;
        }
        if ui
            .button("+ Cube")
            .on_hover_text("Add a new Cube mesh to the scene")
            .clicked()
        {
            actions.spawn_mesh = Some(("Cube", geo_kernel::Primitives::create_cube(2.0)));
        }
        let has_sel = state.selected_node.is_some();
        if ui
            .add_enabled(has_sel, egui::Button::new("Dup"))
            .on_hover_text("Duplicate selected object (Shift+D)")
            .clicked()
        {
            actions.trigger_duplicate_node = true;
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Del"))
            .on_hover_text("Delete selected object (X / Del)")
            .clicked()
        {
            actions.delete_selected = true;
        }
    });

    ui.collapsing("Hierarchy & Parenting", |ui| {
        if let Some(prev) = state.previous_selected_node {
            let prev_name = state
                .scene
                .nodes
                .get(prev)
                .map(|n| n.name.as_str())
                .unwrap_or("None");
            ui.label(format!("Parent Target: {}", prev_name));
        } else {
            ui.label("Parent Target: None");
        }

        ui.horizontal(|ui| {
            let can_parent = state.selected_node.is_some()
                && state.previous_selected_node.is_some()
                && state.selected_node != state.previous_selected_node;
            if ui
                .add_enabled(can_parent, egui::Button::new("Parent (P)"))
                .clicked()
            {
                actions.trigger_parent = true;
            }
            if ui
                .add_enabled(
                    state.selected_node.is_some(),
                    egui::Button::new("Unparent (Shift+P)"),
                )
                .clicked()
            {
                actions.trigger_unparent = true;
            }
            if ui
                .add_enabled(can_parent, egui::Button::new("Join (Ctrl+J)"))
                .clicked()
            {
                actions.trigger_join_meshes = true;
            }
        });

        if ui.button("Delete Selected (X)").clicked() {
            actions.delete_selected = true;
        }
    });

    ui.separator();

    let mut node_to_select = None;
    let mut toggle_vis = None;
    let mut rename_start: Option<NodeId> = None;
    let mut rename_commit: Option<(NodeId, String)> = None;
    let root_nodes = state.scene.root_nodes.clone();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if root_nodes.is_empty() {
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Scene is empty").weak());
                    ui.label(
                        egui::RichText::new("Click + Cube above or Add > Mesh to start.")
                            .small()
                            .weak(),
                    );
                });
            } else {
                for root_id in root_nodes {
                    draw_outliner_tree_node(
                        ui,
                        &state.scene,
                        root_id,
                        0,
                        state.selected_node,
                        &state.selected_nodes,
                        &mut node_to_select,
                        &mut toggle_vis,
                        &state.outliner_filter,
                        state.outliner_renaming,
                        &mut state.outliner_rename_buf,
                        &mut rename_start,
                        &mut rename_commit,
                    );
                }
            }
        });

    if let Some(new_sel) = node_to_select {
        if state.shift_pressed {
            if state.selected_nodes.contains(&new_sel) {
                state.selected_nodes.remove(&new_sel);
                if state.selected_node == Some(new_sel) {
                    state.selected_node = state.selected_nodes.iter().copied().next();
                }
            } else {
                state.selected_nodes.insert(new_sel);
                state.previous_selected_node = state.selected_node;
                state.selected_node = Some(new_sel);
            }
        } else {
            state.selected_nodes.clear();
            state.selected_nodes.insert(new_sel);
            if state.selected_node != Some(new_sel) {
                state.previous_selected_node = state.selected_node;
                state.selected_node = Some(new_sel);
            }
        }
    }
    if let Some(vis_id) = toggle_vis {
        if let Some(node) = state.scene.nodes.get_mut(vis_id) {
            node.visible = !node.visible;
        }
    }
    if let Some(id) = rename_start {
        let name = state
            .scene
            .nodes
            .get(id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        state.outliner_renaming = Some(id);
        state.outliner_rename_buf = name;
    }
    if let Some((id, new_name)) = rename_commit {
        if let Some(node) = state.scene.nodes.get_mut(id) {
            node.name = new_name;
        }
        state.outliner_renaming = None;
        state.outliner_rename_buf = String::new();
    }
}

fn has_matching_child(scene: &SceneGraph, node_id: NodeId, filter: &str) -> bool {
    if let Some(node) = scene.nodes.get(node_id) {
        for &child_id in &node.children {
            if let Some(child) = scene.nodes.get(child_id) {
                if child.name.to_lowercase().contains(&filter.to_lowercase())
                    || has_matching_child(scene, child_id, filter)
                {
                    return true;
                }
            }
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn draw_outliner_tree_node(
    ui: &mut egui::Ui,
    scene: &SceneGraph,
    node_id: NodeId,
    depth: usize,
    selected_node: Option<NodeId>,
    selected_nodes: &std::collections::HashSet<NodeId>,
    node_to_select: &mut Option<NodeId>,
    toggle_vis: &mut Option<NodeId>,
    filter: &str,
    renaming_id: Option<NodeId>,
    rename_buf: &mut String,
    rename_start: &mut Option<NodeId>,
    rename_commit: &mut Option<(NodeId, String)>,
) {
    if let Some(node) = scene.nodes.get(node_id) {
        let matches_filter = filter.is_empty()
            || node.name.to_lowercase().contains(&filter.to_lowercase())
            || has_matching_child(scene, node_id, filter);

        if !matches_filter {
            return;
        }

        let is_active = selected_node == Some(node_id);
        let is_selected = is_active || selected_nodes.contains(&node_id);
        let indent = "  ".repeat(depth);
        let branch = if node.children.is_empty() { " " } else { "v" };
        let kind_badge = match &node.data {
            NodeData::Mesh { .. } => "[M]",
            NodeData::Light { light_type, .. } => match light_type {
                LightType::Directional => "[Sun]",
                LightType::Point => "[Pt]",
                LightType::Spot => "[Spot]",
                LightType::Area { .. } => "[Area]",
            },
            NodeData::Camera { .. } => "[Cam]",
            NodeData::Joint { .. } => "[Bone]",
            NodeData::Curve { .. } => "[Crv]",
            NodeData::Sketch { .. } => "[Skt]",
            NodeData::Transform => "[Grp]",
        };

        ui.horizontal(|ui| {
            let eye_text = if node.visible { "[o]" } else { "[-]" };
            if ui
                .small_button(eye_text)
                .on_hover_text("Toggle Visibility")
                .clicked()
            {
                *toggle_vis = Some(node_id);
            }

            let prefix = format!("{}{} {} ", indent, branch, kind_badge);

            if renaming_id == Some(node_id) {
                // Inline rename: show prefix as plain text then an editable field.
                ui.label(&prefix);
                let edit_resp = ui.add(
                    egui::TextEdit::singleline(rename_buf)
                        .desired_width(120.0)
                        .id(egui::Id::new("outliner_rename").with(node_id)),
                );
                edit_resp.request_focus();
                let committed = edit_resp.lost_focus()
                    || ui.input(|i| i.key_pressed(egui::Key::Enter));
                let cancelled = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if cancelled {
                    *rename_commit = Some((node_id, node.name.clone())); // restore original
                } else if committed {
                    let trimmed = rename_buf.trim().to_owned();
                    let new_name = if trimmed.is_empty() { node.name.clone() } else { trimmed };
                    *rename_commit = Some((node_id, new_name));
                }
            } else {
                let text = format!("{}{}", prefix, node.name);
                let label = if is_active {
                    egui::RichText::new(text)
                        .strong()
                        .color(egui::Color32::from_rgb(255, 195, 75))
                } else if is_selected {
                    egui::RichText::new(text)
                        .strong()
                        .color(egui::Color32::from_rgb(255, 140, 40))
                } else if !node.visible {
                    egui::RichText::new(text).color(egui::Color32::from_rgb(110, 115, 125))
                } else {
                    egui::RichText::new(text)
                };

                let resp = ui.selectable_label(is_selected, label);
                if resp.double_clicked() {
                    *rename_start = Some(node_id);
                } else if resp.clicked() {
                    *node_to_select = Some(node_id);
                }
            }
        });

        for &child_id in &node.children {
            draw_outliner_tree_node(
                ui,
                scene,
                child_id,
                depth + 1,
                selected_node,
                selected_nodes,
                node_to_select,
                toggle_vis,
                filter,
                renaming_id,
                rename_buf,
                rename_start,
                rename_commit,
            );
        }
    }
}
