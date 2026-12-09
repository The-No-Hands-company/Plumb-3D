use geo_kernel::Mesh;
use graph_engine::NodeId;

use crate::commands::SculptStrokeCommand;
use crate::state::AppState;
use crate::types::SubElementLevel;

fn collect_active_vertices(state: &AppState, mesh: &Mesh) -> Vec<geo_kernel::VertexKey> {
    if !state.selected_vertices.is_empty() {
        return state.selected_vertices.iter().copied().collect();
    }
    let mut set = std::collections::HashSet::new();
    for &ek in &state.selected_edges {
        if let Some(edge) = mesh.edges.get(ek) {
            if let Some(he) = mesh.half_edges.get(edge.half_edge) {
                set.insert(he.origin);
                set.insert(he.target);
            }
        }
    }
    for &fk in &state.selected_faces {
        for vk in mesh.face_vertices(fk) {
            set.insert(vk);
        }
    }
    if set.is_empty() {
        mesh.vertices.keys().collect()
    } else {
        set.into_iter().collect()
    }
}

/// Draws Diagnostic / Similarity Selection and Poly Deformers (To Sphere, Flatten, Randomize)
/// for Edit Mode in the Tools inspector.
pub fn draw_mesh_diagnostics_and_deformers(
    ui: &mut egui::Ui,
    state: &mut AppState,
    sel_id: NodeId,
    base_mesh: &Mesh,
) {
    ui.collapsing("Diagnostic & Similarity Selection", |ui| {
        ui.checkbox(&mut state.show_mesh_diagnostics, "Viewport Diagnostics Overlay")
            .on_hover_text("Highlight non-manifold edges (magenta), boundary edges (cyan), N-gons (amber), poles (red), and vertex normal needles (blue)");
        ui.horizontal(|ui| {
            ui.checkbox(&mut state.show_line_art, "Line Art Contours");
            ui.checkbox(&mut state.show_motion_paths, "Motion Paths");
        });
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Non-Manifold").clicked() {
                let edges = base_mesh.select_non_manifold_edges();
                let count = edges.len();
                state.sub_element_level = SubElementLevel::Edge;
                state.selected_edges = edges.into_iter().collect();
                state.set_status_message(format!("Selected {} non-manifold edges", count));
            }
            if ui.small_button("Boundary").clicked() {
                let edges = base_mesh.select_boundary_edges();
                let count = edges.len();
                state.sub_element_level = SubElementLevel::Edge;
                state.selected_edges = edges.into_iter().collect();
                state.set_status_message(format!("Selected {} boundary edges", count));
            }
            if ui.small_button("N-Gons (>4)").clicked() {
                let faces = base_mesh.select_ngon_faces();
                let count = faces.len();
                state.sub_element_level = SubElementLevel::Face;
                state.selected_faces = faces.into_iter().collect();
                state.set_status_message(format!("Selected {} N-gon faces", count));
            }
            if ui.small_button("Poles (>4)").clicked() {
                let verts = base_mesh.select_pole_vertices(5);
                let count = verts.len();
                state.sub_element_level = SubElementLevel::Vertex;
                state.selected_vertices = verts.into_iter().collect();
                state.set_status_message(format!("Selected {} high-valence poles", count));
            }
            if ui.small_button("Similar Normal").clicked() {
                if let Some(&seed_fk) = state.selected_faces.iter().next() {
                    let faces = base_mesh.select_similar_normal_faces(seed_fk, 15.0);
                    let count = faces.len();
                    state.sub_element_level = SubElementLevel::Face;
                    state.selected_faces = faces.into_iter().collect();
                    state.set_status_message(format!("Selected {} similar-normal faces", count));
                } else {
                    state.set_status_message("Select at least 1 face first for Similar Normal");
                }
            }
            if ui.small_button("Same Material").clicked() {
                if let Some(&seed_fk) = state.selected_faces.iter().next() {
                    let faces = base_mesh.select_faces_by_material(seed_fk);
                    let count = faces.len();
                    state.sub_element_level = SubElementLevel::Face;
                    state.selected_faces = faces.into_iter().collect();
                    state.set_status_message(format!("Selected {} faces with same material", count));
                } else {
                    state.set_status_message("Select at least 1 face first for Same Material");
                }
            }
            if ui.small_button("Interior Faces").clicked() {
                let faces = base_mesh.select_interior_faces();
                let count = faces.len();
                state.sub_element_level = SubElementLevel::Face;
                state.selected_faces = faces.into_iter().collect();
                state.set_status_message(format!("Selected {} interior faces", count));
            }
            if ui.small_button("Checker 2nd").clicked() {
                let edges: Vec<_> = state.selected_edges.iter().copied().collect();
                let filtered = Mesh::checker_deselect_edges(&edges, 2);
                let count = filtered.len();
                state.selected_edges = filtered.into_iter().collect();
                state.set_status_message(format!("Checker deselected to {} edges", count));
            }
            if ui.small_button("Linked Flat").clicked() {
                if let Some(fk) = state.selected_faces.iter().copied().next() {
                    let faces = base_mesh.select_linked_flat(fk, 15.0_f32.to_radians());
                    let count = faces.len();
                    state.sub_element_level = SubElementLevel::Face;
                    state.selected_faces = faces.into_iter().collect();
                    state.set_status_message(format!("Selected {} linked flat faces", count));
                } else {
                    state.set_status_message("Select a face first for Linked Flat");
                }
            }
        });
    });

    ui.collapsing("Poly Deformers (To Sphere / Flatten / Randomize)", |ui| {
        let mut pending_mesh: Option<(&'static str, Mesh)> = None;
        let verts = collect_active_vertices(state, base_mesh);

        ui.horizontal_wrapped(|ui| {
            if ui.small_button("To Sphere").clicked() {
                let mut m = base_mesh.clone();
                if m.to_sphere(&verts, 1.0).is_ok() {
                    pending_mesh = Some(("To Sphere", m));
                }
            }
            if ui.small_button("Flatten X").clicked() {
                let mut m = base_mesh.clone();
                if m.flatten_vertices(&verts, Some(0)).is_ok() {
                    pending_mesh = Some(("Flatten X", m));
                }
            }
            if ui.small_button("Flatten Y").clicked() {
                let mut m = base_mesh.clone();
                if m.flatten_vertices(&verts, Some(1)).is_ok() {
                    pending_mesh = Some(("Flatten Y", m));
                }
            }
            if ui.small_button("Flatten Z").clicked() {
                let mut m = base_mesh.clone();
                if m.flatten_vertices(&verts, Some(2)).is_ok() {
                    pending_mesh = Some(("Flatten Z", m));
                }
            }
            if ui.small_button("Flatten Normal").clicked() {
                let mut m = base_mesh.clone();
                if m.flatten_vertices(&verts, None).is_ok() {
                    pending_mesh = Some(("Flatten Normal", m));
                }
            }
            if ui.small_button("Randomize").clicked() {
                let mut m = base_mesh.clone();
                if m.randomize_vertices(&verts, 0.04, 1337).is_ok() {
                    pending_mesh = Some(("Randomize Vertices", m));
                }
            }
        });

        if let Some((op_name, new_mesh)) = pending_mesh {
            let cmd = Box::new(SculptStrokeCommand {
                node_id: sel_id,
                brush_name: op_name.to_string(),
                old_mesh: base_mesh.clone(),
                new_mesh,
            });
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.set_status_message(format!("Applied {} (Ctrl+Z to Undo)", op_name));
            }
        }
    });
}
