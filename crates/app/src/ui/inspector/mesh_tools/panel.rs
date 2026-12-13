use crate::state::AppState;
use crate::types::*;
use crate::ui::actions::UiActions;
use geo_kernel::*;
use graph_engine::{NodeData, NodeId};

use super::cleanup_and_uv::draw_cleanup_and_uv_sections;

pub fn draw_mesh_tools_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    actions: &mut UiActions,
    sel_id: NodeId,
) {
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if state.interaction_mode == InteractionMode::Edit {
            ui.heading("Sub-Element Selection (1 / 2 / 3)");
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        state.sub_element_level == SubElementLevel::Vertex,
                        "1. Vertex",
                    )
                    .clicked()
                {
                    state.sub_element_level = SubElementLevel::Vertex;
                }
                if ui
                    .selectable_label(state.sub_element_level == SubElementLevel::Edge, "2. Edge")
                    .clicked()
                {
                    state.sub_element_level = SubElementLevel::Edge;
                }
                if ui
                    .selectable_label(state.sub_element_level == SubElementLevel::Face, "3. Face")
                    .clicked()
                {
                    state.sub_element_level = SubElementLevel::Face;
                }
                if ui
                    .selectable_label(state.is_box_selecting, "Box Select (B)")
                    .clicked()
                {
                    state.is_box_selecting = !state.is_box_selecting;
                }
            });

            ui.horizontal(|ui| match state.sub_element_level {
                SubElementLevel::Vertex => {
                    ui.label(format!(
                        "Selected: {} vertices",
                        state.selected_vertices.len()
                    ));
                }
                SubElementLevel::Edge => {
                    ui.label(format!("Selected: {} edges", state.selected_edges.len()));
                }
                SubElementLevel::Face => {
                    ui.label(format!("Selected: {} faces", state.selected_faces.len()));
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Select All (A)").clicked() {
                    actions.trigger_select_all = true;
                }
                if ui.button("Deselect (Alt+A)").clicked() {
                    actions.trigger_deselect_all = true;
                }
                if ui.button("Invert (Ctrl+I)").clicked() {
                    actions.trigger_invert_selection = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Grow (+)").clicked() {
                    actions.trigger_grow_selection = true;
                }
                if ui.button("Shrink (-)").clicked() {
                    actions.trigger_shrink_selection = true;
                }
                if state.sub_element_level == SubElementLevel::Face
                    || state.sub_element_level == SubElementLevel::Edge
                {
                    if ui
                        .button("Loop (Alt+L)")
                        .on_hover_text(
                            "Select full Face loop or Edge loop (or Double-Click in viewport)",
                        )
                        .clicked()
                    {
                        actions.trigger_edge_loop = true;
                    }
                }
                if state.sub_element_level == SubElementLevel::Edge {
                    if ui.button("Ring (Alt+R)").clicked() {
                        actions.trigger_edge_ring = true;
                    }
                    if ui.button("Crease (Shift+E)").clicked() {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let edges: Vec<EdgeKey> =
                                state.selected_edges.iter().copied().collect();
                            if !edges.is_empty() {
                                state.edge_crease_modal_edges = edges.clone();
                                state.edge_crease_modal_original_weights = edges
                                    .iter()
                                    .map(|&ek| (ek, base_mesh.get_edge_crease(ek)))
                                    .collect();
                                state.edge_crease_modal_weight = state
                                    .edge_crease_modal_original_weights
                                    .first()
                                    .map(|&(_, w)| w)
                                    .unwrap_or(0.0);
                                state.edge_crease_modal_start_mouse =
                                    state.last_mouse_pos.unwrap_or((0.0, 0.0));
                                state.edge_crease_modal_active = true;
                            }
                        }
                    }
                    if ui.button("Clear Crease").clicked() {
                        actions.trigger_clear_crease = true;
                    }
                }
            });

            ui.separator();
            ui.heading("Soft Selection / Proportional (O)");
            ui.checkbox(&mut state.proportional_editing, "Enabled (O)");
            if state.proportional_editing {
                ui.add(
                    egui::Slider::new(&mut state.proportional_radius, 0.2..=10.0).text("Radius"),
                );
            }
            ui.separator();

            ui.heading("Direct Operators (BMesh)");
            ui.add(
                egui::Slider::new(&mut state.extrude_distance, 0.1..=3.0).text("Extrude Distance"),
            );
            if ui.button("Extrude Face (Ctrl+E)").clicked() {
                actions.trigger_extrude = true;
            }

            ui.add_space(5.0);
            ui.add(egui::Slider::new(&mut state.inset_factor, 0.05..=0.95).text("Inset Factor"));
            ui.checkbox(&mut state.inset_individual, "Individual Faces (I)");
            ui.horizontal(|ui| {
                if ui.button("Inset Faces (I)").clicked() {
                    actions.trigger_inset = true;
                }
                if ui.button("Flip Normals (Alt+N)").clicked() {
                    actions.trigger_flip_normals = true;
                }
            });

            ui.add_space(5.0);
            ui.add(egui::Slider::new(&mut state.bevel_offset, 0.05..=1.5).text("Bevel Offset"));
            ui.add(egui::Slider::new(&mut state.bevel_inset, 0.05..=1.0).text("Bevel Inset"));
            ui.horizontal(|ui| {
                if ui.button("Bevel Face (Ctrl+B)").clicked() {
                    actions.trigger_bevel = true;
                }
                if ui.button("Un-Bevel (Alt+Shift+B)").clicked() {
                    actions.trigger_un_bevel = true;
                }
                if ui.button("Dissolve Faces").clicked() {
                    actions.trigger_dissolve_faces = true;
                }
            });

            ui.add_space(5.0);
            ui.collapsing("Bisect / Slice Plane (3ds Max / Blender)", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Plane:");
                    ui.radio_value(&mut state.bisect_plane_axis, 0, "YZ");
                    ui.radio_value(&mut state.bisect_plane_axis, 1, "XZ");
                    ui.radio_value(&mut state.bisect_plane_axis, 2, "XY");
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.bisect_clear_positive, "Clear (+)");
                    ui.checkbox(&mut state.bisect_clear_negative, "Clear (-)");
                    ui.checkbox(&mut state.bisect_fill_cut, "Fill Cap");
                });
                if ui.button("Execute Bisect Cut").clicked() {
                    actions.trigger_bisect = true;
                }
            });

            ui.add_space(5.0);
            ui.add(egui::Slider::new(&mut state.loop_cut_ratio, 0.1..=0.9).text("Cut Ratio"));
            ui.horizontal(|ui| {
                if ui.button("Split Quad").clicked() {
                    actions.trigger_split_quad = true;
                }
                if ui.button("Loop Cut Ring (Ctrl+R)").clicked() {
                    actions.trigger_loop_cut = true;
                }
                if ui.button("Poke Face (Alt+P)").clicked() {
                    actions.trigger_poke_face = true;
                }
                if ui.button("Separate (P)").clicked() {
                    actions.trigger_separate_faces = true;
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("To Sphere (Shift+Alt+S)").on_hover_text("Cast selected vertices outward to a sphere shape (Blender: To Sphere)").clicked() {
                    actions.trigger_to_sphere = true;
                }
                if ui.button("Flatten Verts").on_hover_text("Flatten selected vertices to their average plane").clicked() {
                    actions.trigger_flatten_verts = true;
                }
                if ui.button("Align to X").on_hover_text("Snap all selected vertices to the median X value").clicked() {
                    actions.trigger_align_verts_x = true;
                }
                if ui.button("Align to Y").on_hover_text("Snap all selected vertices to the median Y value").clicked() {
                    actions.trigger_align_verts_y = true;
                }
                if ui.button("Align to Z").on_hover_text("Snap all selected vertices to the median Z value").clicked() {
                    actions.trigger_align_verts_z = true;
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("Connect Vertices (J)").clicked() {
                    actions.trigger_connect_vertices = true;
                }
                if ui.button("Bevel Edge").clicked() {
                    actions.trigger_bevel_edge = true;
                }
                if ui.button("Subdivide Edge").clicked() {
                    actions.trigger_split_edge = true;
                }
                if ui.button("Dissolve Edge (X)").clicked() {
                    actions.trigger_dissolve_edge = true;
                }
            });

            ui.add_space(5.0);
            ui.collapsing("Triangulate Faces (Ctrl+T)", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Quad:");
                    egui::ComboBox::from_id_salt("edit_tri_quad")
                        .selected_text(format!("{:?}", state.triangulate_quad_method))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut state.triangulate_quad_method,
                                QuadMethod::Beauty,
                                "Beauty",
                            );
                            ui.selectable_value(
                                &mut state.triangulate_quad_method,
                                QuadMethod::ShortestDiagonal,
                                "Shortest Diagonal",
                            );
                            ui.selectable_value(
                                &mut state.triangulate_quad_method,
                                QuadMethod::Fixed,
                                "Fixed",
                            );
                            ui.selectable_value(
                                &mut state.triangulate_quad_method,
                                QuadMethod::Alternate,
                                "Alternate",
                            );
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("N-gon:");
                    egui::ComboBox::from_id_salt("edit_tri_ngon")
                        .selected_text(format!("{:?}", state.triangulate_ngon_method))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut state.triangulate_ngon_method,
                                NgonMethod::EarClipping,
                                "Ear Clipping",
                            );
                            ui.selectable_value(
                                &mut state.triangulate_ngon_method,
                                NgonMethod::Fan,
                                "Fan",
                            );
                        });
                });
                if ui.button("Execute Triangulate (Ctrl+T)").clicked() {
                    actions.trigger_triangulate = true;
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut state.vertex_bevel_offset, 0.05..=1.0).text("V-Offset"),
                );
                if ui.button("Bevel Vertex (Ctrl+Shift+B)").clicked() {
                    actions.trigger_bevel_vertex = true;
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("Merge at Center (M)").clicked() {
                    actions.trigger_merge_vertices = true;
                }
                ui.checkbox(&mut state.x_mirror_editing, "X-Mirror Symmetry");
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut state.edge_slide_factor, -1.0..=1.0)
                        .text("Slide Factor"),
                );
                if ui.button("Slide (G, G)").clicked() {
                    actions.trigger_slide_edges = true;
                }
                if ui.button("Shrink/Fatten (Alt+S)").clicked() {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        state.modal_edit = Some(crate::state::ModalEditState {
                            kind: crate::state::ModalEditKind::ShrinkFatten,
                            node_id: sel_id,
                            old_mesh: base_mesh.clone(),
                            amount: 0.05,
                            segments: 1,
                            even: false,
                            clamp: true,
                        });
                    }
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("Mark Sharp (Ctrl+E)").clicked() {
                    actions.trigger_mark_sharp = true;
                }
                if ui.button("Clear Sharp").clicked() {
                    actions.trigger_clear_sharp = true;
                }
            });


            draw_cleanup_and_uv_sections(ui, state, actions, sel_id);
        }

        if state.interaction_mode == InteractionMode::VertexPaint {
            super::super::paint::draw_vertex_paint_tools(ui, state, actions);
        }

        if state.interaction_mode == InteractionMode::TexturePaint {
            super::super::paint::draw_texture_paint_tools(ui, state);
        }
    }
}
