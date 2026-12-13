//! Object-Mode Everyday Actions & Sketch/Curve Tool Strips for the Left Tool Strip.

use graph_engine::NodeData;

use crate::state::AppState;
use crate::types::{InteractionMode, SketchTool};

/// Renders Object-Mode quick actions (Duplicate, Delete, Ground Y=0, Mirror, Boolean).
pub fn render_sketch_curve_tools(state: &mut AppState, ui: &mut egui::Ui, btn_w: f32) {
    if state.interaction_mode == InteractionMode::Sketch {
        ui.label(
            egui::RichText::new("SKETCH")
                .size(10.0)
                .strong()
                .color(egui::Color32::from_rgb(110, 220, 180)),
        );
        for (tool, label, tip) in [
            (SketchTool::Select, "Select", "Pick sketch entities"),
            (SketchTool::Line, "Line", "Draw straight 2D segments"),
            (SketchTool::Rectangle, "Rect", "Draw constrained rectangle"),
            (SketchTool::Circle, "Circle", "Draw circle from center & radius"),
            (SketchTool::Arc, "Arc", "Draw 3-point arc"),
            (SketchTool::Dimension, "Dim", "Add length/radius constraint"),
        ] {
            if ui
                .add_sized(
                    [btn_w, 20.0],
                    egui::SelectableLabel::new(state.sketch_tool == tool, label),
                )
                .on_hover_text(tip)
                .clicked()
            {
                state.sketch_tool = tool;
            }
        }
        ui.horizontal(|ui| {
            let sketch_id = crate::ui::overlays::sketch_overlay::find_active_sketch_node(state);
            if ui.small_button("H").on_hover_text("Add Horizontal constraint").clicked() {
                if let Some(id) = sketch_id {
                    crate::ui::overlays::sketch_overlay::add_constraint_to_active(
                        state,
                        id,
                        geo_kernel::ConstraintType::Horizontal {
                            pt_a: geo_kernel::SketchPointId(0),
                            pt_b: geo_kernel::SketchPointId(1),
                        },
                    );
                }
            }
            if ui.small_button("V").on_hover_text("Add Vertical constraint").clicked() {
                if let Some(id) = sketch_id {
                    crate::ui::overlays::sketch_overlay::add_constraint_to_active(
                        state,
                        id,
                        geo_kernel::ConstraintType::Vertical {
                            pt_a: geo_kernel::SketchPointId(0),
                            pt_b: geo_kernel::SketchPointId(1),
                        },
                    );
                }
            }
            if ui.small_button("Coinc").on_hover_text("Add Coincident constraint").clicked() {
                if let Some(id) = sketch_id {
                    crate::ui::overlays::sketch_overlay::add_constraint_to_active(
                        state,
                        id,
                        geo_kernel::ConstraintType::Coincident {
                            pt_a: geo_kernel::SketchPointId(0),
                            pt_b: geo_kernel::SketchPointId(1),
                        },
                    );
                }
            }
            if ui.small_button("Solve").on_hover_text("Solve 2D Sketch constraints").clicked() {
                if let Some(id) = sketch_id {
                    crate::ui::overlays::sketch_overlay::solve_active_sketch(state, id);
                }
            }
        });
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("+ Sketch"))
            .on_hover_text("Create a new 2D Parametric Sketch on the active workplane")
            .clicked()
        {
            let count = state
                .scene
                .nodes
                .values()
                .filter(|n| matches!(n.data, NodeData::Sketch { .. }))
                .count()
                + 1;
            let cmd = Box::new(crate::commands::CreateSketchNodeCommand {
                name: format!("Sketch_{}", count),
                workplane: state.workplane,
                created_node_id: None,
            });
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                if let Some(id) = state.scene.nodes.keys().last() {
                    state.selected_node = Some(id);
                }
                state.set_status_message("Created new 2D Sketch");
            }
        }
        ui.add_sized(
            [btn_w, 18.0],
            egui::DragValue::new(&mut state.sketch_extrude_depth)
                .speed(0.2)
                .range(0.05..=500.0)
                .prefix("Depth "),
        );
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Extrude"))
            .on_hover_text("Extrude active 2D Sketch closed profile into a 3D solid")
            .clicked()
        {
            if let Some(sketch_id) = crate::ui::overlays::sketch_overlay::find_active_sketch_node(state) {
                let cmd = Box::new(crate::commands::ExtrudeSketchCommand::new(
                    sketch_id,
                    state.sketch_extrude_depth,
                ));
                match state.history.execute(cmd, &mut state.scene) {
                    Ok(()) => {
                        state.sync_gpu_meshes();
                        state.interaction_mode = InteractionMode::Object;
                        state.set_status_message("Extruded 2D Sketch into 3D Mesh!");
                    }
                    Err(e) => state.set_status_message(e),
                }
            } else {
                state.set_status_message("Select or draw a 2D Sketch first.");
            }
        }
        ui.separator();
    } else if state.interaction_mode == InteractionMode::CurveEdit {
        ui.label(
            egui::RichText::new("CURVE")
                .size(10.0)
                .strong()
                .color(egui::Color32::from_rgb(110, 200, 255)),
        );
        if ui
            .add_sized(
                [btn_w, 22.0],
                egui::SelectableLabel::new(state.curve_pen_active, "Pen (P)"),
            )
            .on_hover_text("Bezier Curve Pen (P)\nClick to place spline points.")
            .clicked()
        {
            state.curve_pen_active = !state.curve_pen_active;
            if state.curve_pen_active {
                state.curve_pen_points.clear();
                state.curve_pen_is_closed = false;
            }
        }
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Close Loop"))
            .on_hover_text("Toggle closed/open spline on active curve.")
            .clicked()
        {
            if let Some(sel_id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                    if let NodeData::Curve {
                        spline,
                        cached_render_mesh,
                        ..
                    } = &mut node.data
                    {
                        spline.is_closed = !spline.is_closed;
                        *cached_render_mesh = None;
                        state.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Tube -> Mesh"))
            .on_hover_text("Convert active 3D Curve into a beveled Tube Mesh")
            .clicked()
        {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(crate::commands::ConvertCurveToMeshCommand {
                    node_id: sel_id,
                    old_spline: None,
                    old_bevel_radius: 0.05,
                    old_bevel_resolution: 8,
                    old_profile_shape: geo_kernel::ProfileShape::Circle,
                });
                match state.history.execute(cmd, &mut state.scene) {
                    Ok(()) => {
                        state.sync_gpu_meshes();
                        state.interaction_mode = InteractionMode::Object;
                        state.set_status_message("Converted Curve to Tube Mesh!");
                    }
                    Err(e) => state.set_status_message(e),
                }
            } else {
                state.set_status_message("Select a Curve first.");
            }
        }
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Lathe 360"))
            .on_hover_text("Revolve active 3D Curve 360 degrees around Y into a solid Mesh")
            .clicked()
        {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(crate::commands::LatheCurveCommand {
                    curve_node_id: sel_id,
                    segments: 24,
                    angle_degrees: 360.0,
                    created_node_id: None,
                });
                match state.history.execute(cmd, &mut state.scene) {
                    Ok(()) => {
                        state.sync_gpu_meshes();
                        state.interaction_mode = InteractionMode::Object;
                        state.set_status_message("Revolved Curve 360 deg into 3D Mesh!");
                    }
                    Err(e) => state.set_status_message(e),
                }
            } else {
                state.set_status_message("Select a Curve first.");
            }
        }
        ui.horizontal(|ui| {
            if ui.small_button("Fillet").on_hover_text("Fillet curve corners (r=0.2m)").clicked() {
                if let Some(sel_id) = state.selected_node {
                    let cmd = Box::new(crate::commands::FilletCurveCommand::all(sel_id, 0.2));
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Filleted curve corners! (Ctrl+Z to Undo)");
                    }
                }
            }
            if ui.small_button("Chamfer").on_hover_text("Chamfer curve corners (d=0.2m)").clicked() {
                if let Some(sel_id) = state.selected_node {
                    let knots: Vec<usize> = state.selected_curve_knot.into_iter().collect();
                    let cmd = Box::new(crate::commands::ChamferCurveCommand::new(sel_id, 0.2, knots));
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Chamfered curve corners! (Ctrl+Z to Undo)");
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.small_button("Trim").on_hover_text("Trim first selected curve against second selected curve").clicked() {
                let curves: Vec<_> = state.selected_nodes.iter().copied().filter(|&id| {
                    state.scene.nodes.get(id).is_some_and(|n| matches!(n.data, NodeData::Curve { .. }))
                }).collect();
                if curves.len() >= 2 {
                    let cmd = Box::new(crate::commands::TrimCurveCommand::new(curves[0], curves[1], false, 0.05));
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Trimmed curve! (Ctrl+Z to Undo)");
                    }
                } else {
                    state.set_status_message("Select 2 curves (Shift+Click) to Trim.");
                }
            }
            if ui.small_button("G1 Arc").on_hover_text("Connect two curves (or knots) with a G1 tangent arc").clicked() {
                let curves: Vec<_> = state.selected_nodes.iter().copied().filter(|&id| {
                    state.scene.nodes.get(id).is_some_and(|n| matches!(n.data, NodeData::Curve { .. }))
                }).collect();
                let cmd = if curves.len() >= 2 {
                    Some(Box::new(crate::commands::ConnectTangentArcCommand::new(curves[0], usize::MAX, curves[1], 0)))
                } else if let Some(sel_id) = state.selected_node {
                    let ka = state.selected_curve_knot.unwrap_or(0);
                    Some(Box::new(crate::commands::ConnectTangentArcCommand::new(sel_id, ka, sel_id, ka.saturating_add(1))))
                } else {
                    None
                };
                if let Some(c) = cmd {
                    if state.history.execute(c, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Connected G1 Tangent Arc! (Ctrl+Z to Undo)");
                    }
                }
            }
        });
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Skin Cage"))
            .on_hover_text("Skin Intersecting Scene Curves\nDetect closed 3/4-sided spline loops and build smooth Coons patches.")
            .clicked()
        {
            let cage = crate::commands::build_cage_from_scene_curves(&state.scene);
            let cmd = Box::new(crate::commands::SkinSplineCageCommand::from_cage(
                "SplineCage_Patch",
                &cage,
                8,
            ));
            match state.history.execute(cmd, &mut state.scene) {
                Ok(()) => {
                    state.sync_gpu_meshes();
                    state.interaction_mode = InteractionMode::Object;
                    state.set_status_message("Skinned 3D Spline Cage into Coons patches!");
                }
                Err(e) => state.set_status_message(e),
            }
        }
        if ui
            .add_sized([btn_w, 20.0], egui::Button::new("Demo Dome"))
            .on_hover_text("Build & Skin a 4-Patch Curved Dome Spline Cage")
            .clicked()
        {
            let cage = geo_kernel::SplineCage::demo_dome();
            let cmd = Box::new(crate::commands::SkinSplineCageCommand::from_cage(
                "SplineDome_Patch",
                &cage,
                8,
            ));
            if state.history.execute(cmd, &mut state.scene).is_ok() {
                state.sync_gpu_meshes();
                state.interaction_mode = InteractionMode::Object;
                state.set_status_message("Built 4-patch Spline Cage Dome!");
            }
        }
        ui.separator();
    }
}
