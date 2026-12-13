//! Viewport Overlay and Interactive Tooling for 2D CAD Constraint Sketcher.
//!
//! Provides top floating toolbar, workplane grid, entity rendering,
//! clickable live dimension callout badges, and mouse drafting interaction.

use core_math::{vec2, Vec2};
use geo_kernel::{
    solve_sketch, ConstraintType, SolverConfig,
};
use graph_engine::{NodeData, NodeId};

use crate::commands::modeling::sketch::{
    ExtrudeSketchCommand,
};
use crate::state::AppState;
use crate::types::SketchTool;

/// Main entry point for sketcher viewport rendering.

use super::viewport_draw::{add_constraint_to_active, render_sketch_geometry_and_dimensions, solve_active_sketch};

pub fn render(state: &mut AppState) {
    let sketch_node_id = find_active_sketch_node(state);

    // If sketch is not active and no sketch node is selected, skip rendering
    if !state.sketch_active && sketch_node_id.is_none() {
        return;
    }

    let node_id = match sketch_node_id {
        Some(id) => id,
        None => return,
    };

    render_sketch_toolbar(state, node_id);
    render_sketch_geometry_and_dimensions(state, node_id);
}

/// Finds the selected or first active sketch node in the scene.
pub fn find_active_sketch_node(state: &AppState) -> Option<NodeId> {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if matches!(node.data, NodeData::Sketch { .. }) {
                return Some(sel_id);
            }
        }
    }
    state.scene.nodes.iter().find_map(|(id, node)| {
        if matches!(node.data, NodeData::Sketch { .. }) {
            Some(id)
        } else {
            None
        }
    })
}

/// Renders the floating CAD Sketcher toolbar at the top of the viewport.
pub(super) fn render_sketch_toolbar(state: &mut AppState, node_id: NodeId) {
    let ctx = state.egui_ctx.clone();
    let tokens = crate::ui::theme::ThemeTokens::from_preset(state.current_theme);

    egui::Window::new("cad_sketcher_toolbar")
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 48.0))
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .frame(tokens.accent_frame(&ctx, egui::Margin::symmetric(12.0, 6.0), 1.0_f32))
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("CAD SKETCHER")
                        .strong()
                        .color(tokens.accent),
                );
                ui.separator();

                // Tool Selectors
                let tools = [
                    (SketchTool::Select, "Select"),
                    (SketchTool::Line, "Line"),
                    (SketchTool::Rectangle, "Rect"),
                    (SketchTool::Circle, "Circle"),
                    (SketchTool::Dimension, "Dimension"),
                ];

                for (tool, label) in tools {
                    let is_active = state.sketch_tool == tool;
                    if ui.selectable_label(is_active, label).clicked() {
                        state.sketch_tool = tool;
                        state.sketch_in_progress_point = None;
                    }
                }

                ui.separator();

                // Quick Constraints Menu
                ui.menu_button("Constraints ▾", |ui| {
                    if ui.button("— Horizontal").clicked() {
                        add_constraint_to_active(
                            state,
                            node_id,
                            ConstraintType::Horizontal {
                                pt_a: geo_kernel::SketchPointId(0),
                                pt_b: geo_kernel::SketchPointId(1),
                            },
                        );
                        ui.close_menu();
                    }
                    if ui.button("| Vertical").clicked() {
                        add_constraint_to_active(
                            state,
                            node_id,
                            ConstraintType::Vertical {
                                pt_a: geo_kernel::SketchPointId(0),
                                pt_b: geo_kernel::SketchPointId(1),
                            },
                        );
                        ui.close_menu();
                    }
                    if ui.button("⛓ Coincident").clicked() {
                        add_constraint_to_active(
                            state,
                            node_id,
                            ConstraintType::Coincident {
                                pt_a: geo_kernel::SketchPointId(0),
                                pt_b: geo_kernel::SketchPointId(1),
                            },
                        );
                        ui.close_menu();
                    }
                });

                // Solve Button
                if ui.button("⚡ Solve").clicked() {
                    solve_active_sketch(state, node_id);
                }

                ui.separator();

                // Extrude Action
                ui.label("Depth:");
                ui.add(
                    egui::DragValue::new(&mut state.sketch_extrude_depth)
                        .speed(1.0)
                        .range(1.0..=500.0)
                        .suffix(" mm"),
                );

                if ui
                    .button(
                        egui::RichText::new("Extrude to Solid")
                            .color(egui::Color32::from_rgb(100, 220, 140))
                            .strong(),
                    )
                    .clicked()
                {
                    let cmd = Box::new(ExtrudeSketchCommand::new(
                        node_id,
                        state.sketch_extrude_depth,
                    ));
                    match state.history.execute(cmd, &mut state.scene) {
                        Ok(()) => {
                            if let Some(solid_id) = state
                                .scene
                                .nodes
                                .iter()
                                .filter(|(_, n)| matches!(n.data, NodeData::Mesh { .. }))
                                .last()
                                .map(|(id, _)| id)
                            {
                                state.sketch_solid_links.insert(
                                    solid_id,
                                    crate::state::SketchSolidLink {
                                        sketch_id: node_id,
                                        depth: state.sketch_extrude_depth,
                                        op: crate::state::SketchFeatureOp::Extrude,
                                    },
                                );
                            }
                            state.sketch_active = false;
                            state.interaction_mode = crate::types::InteractionMode::Object;
                            state.sync_gpu_meshes();
                            state.set_status_message(
                                "Extruded Associative Solid! Editing sketch dimensions updates this solid.",
                            );
                        }
                        Err(e) => state.set_status_message(e),
                    }
                    state.window.request_redraw();
                }

                if ui
                    .button(
                        egui::RichText::new("Revolve 360°")
                            .color(egui::Color32::from_rgb(130, 195, 255))
                            .strong(),
                    )
                    .clicked()
                {
                    let revolved = state.scene.nodes.get(node_id).and_then(|n| {
                        if let NodeData::Sketch { sketch, .. } = &n.data {
                            let mut solved = sketch.clone();
                            let _ = solve_sketch(&mut solved, SolverConfig::default());
                            geo_kernel::revolve_sketch(
                                &solved,
                                Vec2::ZERO,
                                Vec2::Y,
                                std::f32::consts::TAU,
                                32,
                            )
                            .ok()
                            .map(|m| (format!("{}_Revolve", n.name), m))
                        } else {
                            None
                        }
                    });
                    if let Some((rname, rmesh)) = revolved {
                        let solid_id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                            rname,
                            core_math::Transform::IDENTITY,
                            rmesh,
                        ));
                        state.sketch_solid_links.insert(
                            solid_id,
                            crate::state::SketchSolidLink {
                                sketch_id: node_id,
                                depth: 360.0,
                                op: crate::state::SketchFeatureOp::Revolve,
                            },
                        );
                        state.selected_node = Some(solid_id);
                        state.sketch_active = false;
                        state.interaction_mode = crate::types::InteractionMode::Object;
                        state.sync_gpu_meshes();
                        state.set_status_message("Revolved Associative Solid!");
                    } else {
                        state.set_status_message("Close a sketch loop first to revolve.");
                    }
                    state.window.request_redraw();
                }

                if ui.small_button("Sweep").on_hover_text("Sweep closed profile along the first 3D Spline/Curve node").clicked() {
                    let path_info = state.scene.nodes.iter().find_map(|(id, n)| {
                        if let NodeData::Curve { spline, .. } = &n.data {
                            let pts: Vec<_> = if spline.points.len() >= 2 {
                                spline.sample(12)
                            } else {
                                spline.points.iter().map(|bp| bp.position).collect()
                            };
                            Some((id, pts))
                        } else {
                            None
                        }
                    });
                    if let Some((path_node_id, pts)) = path_info {
                        let swept = state.scene.nodes.get(node_id).and_then(|n| {
                            if let NodeData::Sketch { sketch, .. } = &n.data {
                                Some(
                                    geo_kernel::sweep_sketch_along_points(sketch, &pts)
                                        .map(|m| (format!("{}_Sweep", n.name), m)),
                                )
                            } else {
                                None
                            }
                        });
                        match swept {
                            Some(Ok((sname, smesh))) => {
                                let solid_id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                                    sname,
                                    core_math::Transform::IDENTITY,
                                    smesh,
                                ));
                                state.sketch_solid_links.insert(
                                    solid_id,
                                    crate::state::SketchSolidLink {
                                        sketch_id: node_id,
                                        depth: 1.0,
                                        op: crate::state::SketchFeatureOp::Sweep { path_node_id },
                                    },
                                );
                                state.selected_node = Some(solid_id);
                                state.sketch_active = false;
                                state.interaction_mode = crate::types::InteractionMode::Object;
                                state.sync_gpu_meshes();
                                state.set_status_message("Swept Associative Solid along Spline!");
                            }
                            Some(Err(err)) => {
                                state.set_status_message(format!("Sweep failed: {}", err));
                            }
                            None => {}
                        }
                    } else {
                        state.set_status_message("Add a 3D Curve/Spline node first to sweep along.");
                    }
                    state.window.request_redraw();
                }

                if ui.small_button("Loft").on_hover_text("Loft closed profile to a second Sketch node").clicked() {
                    let other_sketch_id = state.scene.nodes.iter().find_map(|(id, n)| {
                        if id != node_id && matches!(n.data, NodeData::Sketch { .. }) {
                            Some(id)
                        } else {
                            None
                        }
                    });
                    if let Some(other_sketch_id) = other_sketch_id {
                        let lofted = match (
                            state.scene.nodes.get(node_id),
                            state.scene.nodes.get(other_sketch_id),
                        ) {
                            (Some(n1), Some(n2)) => match (&n1.data, &n2.data) {
                                (
                                    NodeData::Sketch { sketch: s1, .. },
                                    NodeData::Sketch { sketch: s2, .. },
                                ) => Some(
                                    geo_kernel::loft_sketches(s1, s2)
                                        .map(|m| (format!("{}_Loft", n1.name), m)),
                                ),
                                _ => None,
                            },
                            _ => None,
                        };
                        match lofted {
                            Some(Ok((lname, lmesh))) => {
                                let solid_id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                                    lname,
                                    core_math::Transform::IDENTITY,
                                    lmesh,
                                ));
                                state.sketch_solid_links.insert(
                                    solid_id,
                                    crate::state::SketchSolidLink {
                                        sketch_id: node_id,
                                        depth: 1.0,
                                        op: crate::state::SketchFeatureOp::Loft { other_sketch_id },
                                    },
                                );
                                state.selected_node = Some(solid_id);
                                state.sketch_active = false;
                                state.interaction_mode = crate::types::InteractionMode::Object;
                                state.sync_gpu_meshes();
                                state.set_status_message("Lofted Associative Solid between Sketches!");
                            }
                            Some(Err(err)) => {
                                state.set_status_message(format!("Loft failed: {}", err));
                            }
                            None => {}
                        }
                    } else {
                        state.set_status_message("Create a second Sketch node first to loft.");
                    }
                    state.window.request_redraw();
                }

                ui.separator();
                let mut sketch_op: Option<u8> = None;
                if ui.small_button("Offset").clicked() {
                    sketch_op = Some(0);
                }
                if ui.small_button("Fillet").clicked() {
                    sketch_op = Some(1);
                }
                if ui.small_button("Mirror X").clicked() {
                    sketch_op = Some(2);
                }
                if ui.small_button("Lin Pat").clicked() {
                    sketch_op = Some(3);
                }
                if ui.small_button("Circ Pat").clicked() {
                    sketch_op = Some(4);
                }
                if ui.small_button("Import SVG/DXF").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("2D Vector (*.svg, *.dxf)", &["svg", "dxf"])
                        .pick_file()
                    {
                        match std::fs::read_to_string(&path) {
                            Ok(text) => {
                                let is_dxf = path
                                    .extension()
                                    .and_then(|e| e.to_str())
                                    .is_some_and(|e| e.eq_ignore_ascii_case("dxf"));
                                let mut imported = 0usize;
                                if let Some(node) = state.scene.nodes.get_mut(node_id) {
                                    if let NodeData::Sketch {
                                        sketch,
                                        cached_render_mesh,
                                    } = &mut node.data
                                    {
                                        imported = if is_dxf {
                                            geo_kernel::import_dxf_into_sketch(sketch, &text, 0.05)
                                        } else {
                                            geo_kernel::import_svg_into_sketch(sketch, &text, 0.05)
                                        };
                                        *cached_render_mesh = None;
                                        state.scene.mark_dirty(node_id);
                                    }
                                }
                                state.sync_sketch_solids();
                                state.set_status_message(format!(
                                    "Imported {} 2D vector entities from {}",
                                    imported,
                                    path.display()
                                ));
                            }
                            Err(e) => {
                                state.set_status_message(format!("Failed to read 2D file: {}", e));
                            }
                        }
                    }
                }
                if let Some(op_idx) = sketch_op {
                    let mut affected = 0usize;
                    if let Some(node) = state.scene.nodes.get_mut(node_id) {
                        if let NodeData::Sketch { sketch, cached_render_mesh } = &mut node.data {
                            let (mn, mx) = sketch.bounding_box();
                            let span = (mx - mn).length().max(1.0);
                            affected = match op_idx {
                                0 => sketch.offset_profile(span * 0.08),
                                1 => sketch.fillet_corners(span * 0.06),
                                2 => sketch.mirror_x(),
                                3 => sketch.linear_pattern(3, vec2(span * 0.6, 0.0)),
                                _ => sketch.circular_pattern(4, Vec2::ZERO),
                            };
                            *cached_render_mesh = None;
                            state.scene.mark_dirty(node_id);
                        }
                    }
                    state.sync_sketch_solids();
                    state.set_status_message(format!("Sketch 2D operation affected {} entities", affected));
                    state.window.request_redraw();
                }

                if ui.button("✕ Exit").clicked() {
                    state.sketch_active = false;
                    state.sketch_in_progress_point = None;
                    state.window.request_redraw();
                }

                if let Some(NodeData::Sketch { sketch, .. }) =
                    state.scene.nodes.get(node_id).map(|n| &n.data)
                {
                    let dof_est =
                        (sketch.points.len() as isize * 2) - (sketch.constraints.len() as isize);
                    let (badge_txt, badge_col) = if sketch.constraints.is_empty() {
                        (
                            format!("Unconstrained ({} DOF)", dof_est.max(0)),
                            egui::Color32::from_rgb(235, 180, 75),
                        )
                    } else if dof_est <= 3 {
                        (
                            "Fully Constrained".to_string(),
                            egui::Color32::from_rgb(100, 220, 140),
                        )
                    } else {
                        (
                            format!("Under-Constrained ({} DOF)", dof_est),
                            egui::Color32::from_rgb(120, 190, 255),
                        )
                    };
                    ui.separator();
                    ui.label(egui::RichText::new(badge_txt).small().strong().color(badge_col));
                }
            });
        });
}

