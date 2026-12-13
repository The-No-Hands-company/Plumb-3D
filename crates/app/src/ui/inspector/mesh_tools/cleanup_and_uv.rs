use crate::state::AppState;
use crate::types::*;
use crate::ui::actions::UiActions;
use geo_kernel::*;
use graph_engine::{NodeData, NodeId};

pub(super) fn draw_cleanup_and_uv_sections(
    ui: &mut egui::Ui,
    state: &mut AppState,
    actions: &mut UiActions,
    sel_id: NodeId,
) {
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
            ui.add_space(5.0);
            ui.collapsing("Symmetrize Mesh (Blender / Maya)", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Axis:");
                    ui.selectable_value(&mut state.symmetrize_axis, MirrorAxis::X, "X");
                    ui.selectable_value(&mut state.symmetrize_axis, MirrorAxis::Y, "Y");
                    ui.selectable_value(&mut state.symmetrize_axis, MirrorAxis::Z, "Z");
                });
                ui.horizontal(|ui| {
                    ui.label("Direction:");
                    ui.selectable_value(
                        &mut state.symmetrize_direction,
                        SymmetrizeDirection::PositiveToNegative,
                        "+ to -",
                    );
                    ui.selectable_value(
                        &mut state.symmetrize_direction,
                        SymmetrizeDirection::NegativeToPositive,
                        "- to +",
                    );
                });
                if ui.button("Execute Symmetrize").clicked() {
                    actions.trigger_symmetrize = true;
                }
            });

            ui.add_space(5.0);
            ui.collapsing("Spin Revolve (Lathe)", |ui| {
                ui.add(
                    egui::Slider::new(&mut state.spin_angle_degrees, 15.0..=360.0)
                        .text("Angle (deg)"),
                );
                ui.add(egui::Slider::new(&mut state.spin_steps, 3..=64).text("Steps"));
                if ui.button("Execute Spin").clicked() {
                    actions.trigger_spin = true;
                }
            });

            ui.add_space(5.0);
            ui.collapsing("Mesh Cleanup", |ui| {
                ui.add(
                    egui::Slider::new(&mut state.clean_min_edge_len, 0.0001..=0.1)
                        .text("Min Edge Len"),
                );
                ui.add(
                    egui::Slider::new(&mut state.clean_min_area, 1e-6..=0.01).text("Min Face Area"),
                );
                if ui.button("Clean Degenerate Geometry").clicked() {
                    actions.trigger_clean_degenerate = true;
                }
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("Separate Loose Parts").clicked() {
                    actions.trigger_separate_loose_parts = true;
                }
                if ui.button("Separate by Material").clicked() {
                    actions.trigger_separate_by_material = true;
                }
            });

            ui.add_space(5.0);
            ui.collapsing("Hole Filling & Grid Patch", |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut state.cap_holes_triangulate, "Triangulate Caps");
                    if ui.button("Cap Holes").clicked() {
                        actions.trigger_cap_holes = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut state.grid_fill_span_count, 1..=16).text("Span"));
                    if ui.button("Grid Fill").clicked() {
                        actions.trigger_grid_fill = true;
                    }
                });
            });

            if state.selected_vertices.len() >= 2 {
                ui.add_space(5.0);
                if ui.button("Pick Shortest Path").clicked() {
                    actions.trigger_shortest_path = true;
                }
            }

            if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                if state.sub_element_level == SubElementLevel::Edge
                    && !state.selected_edges.is_empty()
                {
                    ui.group(|ui| {
                        ui.label("Edge Creasing (OpenSubdiv):");
                        let mut crease_val = 0.0_f32;
                        if let Some(&first_ek) = state.selected_edges.iter().next() {
                            if let Some(edge) = base_mesh.edges.get(first_ek) {
                                crease_val = edge.crease_weight;
                            }
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut crease_val, 0.0..=1.0).text("Crease Weight"),
                            )
                            .changed()
                        {
                            for &ek in &state.selected_edges {
                                base_mesh.set_edge_crease(ek, crease_val);
                            }
                            node.is_dirty = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Max Crease (1.0)").clicked() {
                                for &ek in &state.selected_edges {
                                    base_mesh.set_edge_crease(ek, 1.0);
                                }
                                node.is_dirty = true;
                            }
                            if ui.button("Clear Crease (0.0)").clicked() {
                                for &ek in &state.selected_edges {
                                    base_mesh.set_edge_crease(ek, 0.0);
                                }
                                node.is_dirty = true;
                            }
                            if ui.button("Bridge Loops").clicked() {
                                actions.trigger_bridge_edge_loops = true;
                            }
                        });
                    });
                }

                if state.sub_element_level == SubElementLevel::Vertex
                    && !state.selected_vertices.is_empty()
                {
                    ui.group(|ui| {
                        ui.label("Vertex Creasing (OpenSubdiv):");
                        let mut crease_val = 0.0_f32;
                        if let Some(&first_vk) = state.selected_vertices.iter().next() {
                            if let Some(vertex) = base_mesh.vertices.get(first_vk) {
                                crease_val = vertex.crease_weight;
                            }
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut crease_val, 0.0..=1.0).text("Crease Weight"),
                            )
                            .changed()
                        {
                            for &vk in &state.selected_vertices {
                                base_mesh.set_vertex_crease(vk, crease_val);
                            }
                            node.is_dirty = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Max Crease (1.0)").clicked() {
                                for &vk in &state.selected_vertices {
                                    base_mesh.set_vertex_crease(vk, 1.0);
                                }
                                node.is_dirty = true;
                            }
                            if ui.button("Clear Crease (0.0)").clicked() {
                                for &vk in &state.selected_vertices {
                                    base_mesh.set_vertex_crease(vk, 0.0);
                                }
                                node.is_dirty = true;
                            }
                            if ui.button("Merge Center (M)").clicked() {
                                actions.trigger_merge_vertices = true;
                            }
                        });
                    });
                }

                ui.separator();

                ui.collapsing("2D UV Texture Coordinate Editor", |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Planar (Y)").clicked() {
                            actions.trigger_planar_uv = true;
                        }
                        if ui.button("Box (Tri-planar)").clicked() {
                            actions.trigger_box_uv = true;
                        }
                        if ui.button("Cylindrical").clicked() {
                            actions.trigger_cylindrical_uv = true;
                        }
                        if ui.button("Spherical").clicked() {
                            actions.trigger_spherical_uv = true;
                        }
                    });

                    ui.separator();
                    ui.label("Interactive 2D UV Space [0, 1]:");
                    let (response, painter) =
                        ui.allocate_painter(egui::Vec2::new(240.0, 240.0), egui::Sense::hover());
                    let rect = response.rect;
                    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(25, 27, 32));
                    painter.rect_stroke(
                        rect,
                        4.0,
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(70, 75, 85)),
                    );

                    for step in 1..4 {
                        let frac = step as f32 * 0.25;
                        let x = rect.left() + frac * rect.width();
                        let y = rect.top() + frac * rect.height();
                        painter.line_segment(
                            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                            egui::Stroke::new(0.5_f32, egui::Color32::from_rgb(45, 48, 55)),
                        );
                        painter.line_segment(
                            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                            egui::Stroke::new(0.5_f32, egui::Color32::from_rgb(45, 48, 55)),
                        );
                    }

                    let uv_stroke =
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(100, 200, 255));
                    for fk in base_mesh.faces.keys() {
                        let vks = base_mesh.face_vertices(fk);
                        let pts: Vec<egui::Pos2> = vks
                            .iter()
                            .filter_map(|&vk| {
                                base_mesh.vertices.get(vk).map(|v| {
                                    let u = v.uv.x.clamp(0.0, 1.0);
                                    let v_coord = 1.0 - v.uv.y.clamp(0.0, 1.0);
                                    egui::pos2(
                                        rect.left() + u * rect.width(),
                                        rect.top() + v_coord * rect.height(),
                                    )
                                })
                            })
                            .collect();

                        if pts.len() >= 3 {
                            for i in 0..pts.len() {
                                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], uv_stroke);
                            }
                        }
                    }

                    ui.horizontal(|ui| {
                        if ui.button("Normalize [0, 1]").clicked() {
                            let mut min_u = f32::INFINITY;
                            let mut max_u = f32::NEG_INFINITY;
                            let mut min_v = f32::INFINITY;
                            let mut max_v = f32::NEG_INFINITY;
                            for v in base_mesh.vertices.values() {
                                min_u = min_u.min(v.uv.x);
                                max_u = max_u.max(v.uv.x);
                                min_v = min_v.min(v.uv.y);
                                max_v = max_v.max(v.uv.y);
                            }
                            let range_u = (max_u - min_u).max(1e-4);
                            let range_v = (max_v - min_v).max(1e-4);
                            for v in base_mesh.vertices.values_mut() {
                                v.uv.x = (v.uv.x - min_u) / range_u;
                                v.uv.y = (v.uv.y - min_v) / range_v;
                            }
                            node.is_dirty = true;
                        }
                        if ui.button("Flip V").clicked() {
                            for v in base_mesh.vertices.values_mut() {
                                v.uv.y = 1.0 - v.uv.y;
                            }
                            node.is_dirty = true;
                        }
                    });
                });
            }

            ui.separator();
    }
}
