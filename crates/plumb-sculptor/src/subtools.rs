//! Sculptor SubTools (Multi-Mesh Clay Objects) & Mask Shell Extraction.

use app::state::AppState;
use core_math::Transform;
use geo_kernel::{Mesh, Primitives};
use graph_engine::{NodeData, NodeId, SceneNode};

fn append_subtool(state: &mut AppState, name: &str, mesh: Mesh) {
    let id = state
        .scene
        .add_node(SceneNode::new_mesh(name, Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message(format!("Added SubTool: {}", name));
}

/// Draws the SubTools (Clay Objects) list, Append Primitives, and Extract Masked Shell.
pub fn draw_subtools_panel(state: &mut AppState, ui: &mut egui::Ui) {
    ui.separator();
    ui.label(egui::RichText::new("SubTools (Clay Objects)").strong());

    let mut entries: Vec<(NodeId, String, bool, usize)> = state
        .scene
        .nodes
        .iter()
        .filter_map(|(id, node)| match &node.data {
            NodeData::Mesh { base_mesh, .. } => {
                Some((id, node.name.clone(), node.visible, base_mesh.faces.len()))
            }
            _ => None,
        })
        .collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let total = entries.len();
    let mut select_id = None;
    let mut toggle_vis_id = None;
    let mut dup_id = None;
    let mut del_id = None;

    for (id, name, visible, faces) in entries {
        let is_sel = state.selected_node == Some(id);
        ui.horizontal(|ui| {
            if ui
                .selectable_label(is_sel, format!("{} ({}f)", name, faces))
                .clicked()
            {
                select_id = Some(id);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if total > 1 && ui.small_button("X").clicked() {
                    del_id = Some(id);
                }
                if ui.small_button("Dup").clicked() {
                    dup_id = Some(id);
                }
                let vis_lbl = if visible { "Eye" } else { "Off" };
                if ui.small_button(vis_lbl).clicked() {
                    toggle_vis_id = Some(id);
                }
            });
        });
    }

    if let Some(id) = select_id {
        state.selected_node = Some(id);
    }
    if let Some(id) = toggle_vis_id {
        if let Some(node) = state.scene.nodes.get_mut(id) {
            node.visible = !node.visible;
            state.window.request_redraw();
        }
    }
    if let Some(id) = dup_id {
        let dup_data = state.scene.nodes.get(id).and_then(|n| {
            if let NodeData::Mesh { base_mesh, .. } = &n.data {
                Some((format!("{}_Copy", n.name), base_mesh.clone()))
            } else {
                None
            }
        });
        if let Some((name, mesh)) = dup_data {
            append_subtool(state, &name, mesh);
        }
    }
    if let Some(id) = del_id {
        state.scene.remove_node(id);
        if state.selected_node == Some(id) {
            state.selected_node = state
                .scene
                .nodes
                .iter()
                .find(|(_, n)| matches!(n.data, NodeData::Mesh { .. }))
                .map(|(nid, _)| nid);
        }
        state.sync_gpu_meshes();
    }

    ui.add_space(4.0);
    ui.label(egui::RichText::new("Append Clay Primitive").small().strong());
    ui.horizontal_wrapped(|ui| {
        if ui.small_button("+ Sphere").clicked() {
            append_subtool(state, "ClaySphere", Primitives::create_clay_sphere(1.2, 4));
        }
        if ui.small_button("+ PlumbBob").clicked() {
            append_subtool(state, "PlumbBob", Primitives::create_plumb_bob_detailed(32));
        }
        if ui.small_button("+ Block").clicked() {
            append_subtool(state, "ClayBlock", Primitives::create_cube(1.8));
        }
        if ui.small_button("+ Cylinder").clicked() {
            append_subtool(state, "ClayCylinder", Primitives::create_cylinder(0.8, 2.0, 24));
        }
        if ui.small_button("+ Torus").clicked() {
            append_subtool(state, "ClayTorus", Primitives::create_torus(1.0, 0.35, 32, 16));
        }
    });

    ui.add_space(4.0);
    if ui.button("Extract Masked Shell -> New SubTool").clicked() {
        let extracted = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| {
                if let NodeData::Mesh { base_mesh, .. } = &n.data {
                    let shell = base_mesh.extract_masked_mesh(0.35);
                    if !shell.faces.is_empty() {
                        Some((format!("{}_Shell", n.name), shell))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
        });
        if let Some((name, shell)) = extracted {
            append_subtool(state, &name, shell);
        } else {
            state.set_status_message("Paint a sculpt mask first before extracting a shell.");
        }
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::Primitives;

    #[test]
    fn test_subtool_primitives_extract_and_decimate() {
        let mut sphere = Primitives::create_clay_sphere(1.2, 3);
        let orig_faces = sphere.faces.len();
        for (_, v) in sphere.vertices.iter_mut() {
            if v.position.y > 0.2 {
                v.sculpt_mask = 1.0;
            }
        }
        let shell = sphere.extract_masked_mesh(0.35);
        assert!(!shell.faces.is_empty() && shell.faces.len() < orig_faces);

        let dec = sphere.decimate(0.5).expect("decimate succeeds");
        assert!(dec.faces.len() < orig_faces);
    }
}
