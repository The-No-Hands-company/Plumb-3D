//! Solid Modeling Operations UI: Boolean, Chamfer/Fillet, Split, Extrude, Revolve, Sweep, Pattern, Mirror & Shell.

use app::state::AppState;
use core_math::{Vec2, Vec3};
use geo_kernel::boolean::BooleanOp;
use geo_kernel::cad_features::{
    chamfer_or_fillet_sharp_edges, circular_pattern_mesh, extrude_sketch_with_draft,
    linear_pattern_mesh, mirror_mesh_plane,
};
use geo_kernel::operators::shell::{ShellDirection, ShellSettings};
use geo_kernel::{revolve_sketch, sweep_sketch_along_points};
use graph_engine::{NodeData, NodeId};

use super::{selected_mesh_clone, spawn_cad_mesh, AxisChoice, CadToolsState, PatternMode};

pub(super) fn draw_boolean_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    let mesh_nodes: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter(|&(_, n)| matches!(n.data, NodeData::Mesh { .. }))
        .map(|(id, n)| (id, n.name.clone()))
        .collect();

    if tool.boolean_target.is_none() {
        tool.boolean_target = state.selected_node.or_else(|| mesh_nodes.first().map(|x| x.0));
    }
    if tool.boolean_tool.is_none() {
        tool.boolean_tool = mesh_nodes
            .iter()
            .find(|(id, _)| Some(*id) != tool.boolean_target)
            .map(|x| x.0);
    }

    ui.label("Solid CSG Boolean Operation:");
    ui.horizontal(|ui| {
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Union, "Union");
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Difference, "Subtract");
        ui.selectable_value(&mut tool.boolean_op, BooleanOp::Intersection, "Intersect");
    });

    let target_name = tool
        .boolean_target
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("<Select Target>");
    egui::ComboBox::from_label("Target Solid (A)")
        .selected_text(target_name)
        .show_ui(ui, |ui| {
            for (id, name) in &mesh_nodes {
                ui.selectable_value(&mut tool.boolean_target, Some(*id), name);
            }
        });

    let tool_name = tool
        .boolean_tool
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("<Select Tool>");
    egui::ComboBox::from_label("Tool Solid (B)")
        .selected_text(tool_name)
        .show_ui(ui, |ui| {
            for (id, name) in &mesh_nodes {
                ui.selectable_value(&mut tool.boolean_tool, Some(*id), name);
            }
        });

    if ui.button("Execute CSG Boolean").clicked() {
        if let (Some(tid), Some(bid)) = (tool.boolean_target, tool.boolean_tool) {
            if tid == bid {
                state.set_status_message("Target and Tool solids must be different bodies");
                return;
            }
            let mesh_a = state.scene.nodes.get(tid).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some((n.name.clone(), base_mesh.clone())),
                _ => None,
            });
            let mesh_b = state.scene.nodes.get(bid).and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.clone()),
                _ => None,
            });
            if let (Some((name_a, a)), Some(b)) = (mesh_a, mesh_b) {
                match a.boolean(&b, tool.boolean_op) {
                    Ok(res) => spawn_cad_mesh(
                        state,
                        format!("{}_Bool", name_a),
                        res,
                        "Applied CAD CSG Boolean operation",
                    ),
                    Err(err) => state.set_status_message(format!("Boolean failed: {:?}", err)),
                }
            }
        }
    }
}

pub(super) fn draw_chamfer_fillet_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Auto-detect sharp CAD edges and apply mitered Chamfer or Fillet:");
    ui.add(egui::Slider::new(&mut tool.bevel_width, 0.005..=0.5).text("Width / Radius"));
    ui.add(egui::Slider::new(&mut tool.bevel_segments, 1..=8).text("Segments (1=Chamfer)"));
    ui.add(egui::Slider::new(&mut tool.bevel_min_angle, 10.0..=120.0).text("Min Edge Angle°"));

    if ui.button("Apply Chamfer / Fillet to Selected").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            match chamfer_or_fillet_sharp_edges(&mesh, tool.bevel_min_angle, tool.bevel_width, tool.bevel_segments) {
                Ok(out) => {
                    let kind = if tool.bevel_segments <= 1 { "Chamfer" } else { "Fillet" };
                    spawn_cad_mesh(state, format!("{}_{}", name, kind), out, &format!("Applied CAD {} to sharp edges", kind));
                }
                Err(err) => state.set_status_message(format!("Chamfer/Fillet failed: {:?}", err)),
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

pub(super) fn draw_split_body_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Cut Plane:");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::X, "YZ (X)");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::Y, "XZ (Y)");
        ui.selectable_value(&mut tool.split_axis, AxisChoice::Z, "XY (Z)");
    });
    ui.add(egui::Slider::new(&mut tool.split_offset, -10.0..=10.0).text("Plane Offset"));
    ui.checkbox(&mut tool.split_fill_cap, "Cap Cut Faces (Watertight)");

    if ui.button("Split Selected Body into Two Halves").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            let n = tool.split_axis.vec();
            let (pos_half, neg_half) = mesh.split_into_halves(n * tool.split_offset, n, tool.split_fill_cap);
            if !pos_half.faces.is_empty() {
                spawn_cad_mesh(state, format!("{}_HalfA", name), pos_half, "Split body into Half A & Half B");
            }
            if !neg_half.faces.is_empty() {
                spawn_cad_mesh(state, format!("{}_HalfB", name), neg_half, "Split body into Half A & Half B");
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

pub(super) fn draw_draft_extrude_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Extrude Selected 2D Sketch with Casting/Mold Draft Angle:");
    ui.add(egui::Slider::new(&mut tool.draft_depth, 0.05..=5.0).text("Depth"));
    ui.add(egui::Slider::new(&mut tool.draft_angle_deg, -35.0..=35.0).text("Draft Angle°"));
    if ui.button("Extrude With Draft").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            match extrude_sketch_with_draft(&sk, tool.draft_depth, tool.draft_angle_deg) {
                Ok(mesh) => spawn_cad_mesh(state, format!("{}_DraftExtrude", name), mesh, "Extruded 2D Sketch with draft angle"),
                Err(err) => state.set_status_message(format!("Draft extrude failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

pub(super) fn draw_revolve_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Revolve Selected 2D Sketch into a 3D Solid:");
    ui.add(egui::Slider::new(&mut tool.revolve_angle_deg, 15.0..=360.0).text("Angle (deg)"));
    ui.add(egui::Slider::new(&mut tool.revolve_segments, 8..=64).text("Segments"));
    ui.horizontal(|ui| {
        ui.label("Sketch Axis:");
        ui.selectable_value(&mut tool.revolve_axis_y, true, "Y Axis");
        ui.selectable_value(&mut tool.revolve_axis_y, false, "X Axis");
    });

    if ui.button("Revolve Selected Sketch").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            let axis_dir = if tool.revolve_axis_y { Vec2::Y } else { Vec2::X };
            match revolve_sketch(&sk, Vec2::ZERO, axis_dir, tool.revolve_angle_deg.to_radians(), tool.revolve_segments) {
                Ok(mesh) => spawn_cad_mesh(state, format!("{}_Revolve", name), mesh, "Revolved 2D Sketch into 3D solid"),
                Err(err) => state.set_status_message(format!("Revolve failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

pub(super) fn draw_sweep_sketch_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.label("Sweep Selected 2D Sketch Along 3D Curve (or Default S-Bend):");
    let curves: Vec<(NodeId, String)> = state
        .scene
        .nodes
        .iter()
        .filter(|&(_, n)| matches!(n.data, NodeData::Curve { .. }))
        .map(|(id, n)| (id, n.name.clone()))
        .collect();
    let curve_label = tool
        .sweep_curve_id
        .and_then(|id| state.scene.nodes.get(id))
        .map(|n| n.name.as_str())
        .unwrap_or("Default S-Bend Path");
    egui::ComboBox::from_label("Sweep Path")
        .selected_text(curve_label)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut tool.sweep_curve_id, None, "Default S-Bend Path");
            for (id, name) in &curves {
                ui.selectable_value(&mut tool.sweep_curve_id, Some(*id), name);
            }
        });

    if ui.button("Sweep Selected Sketch").clicked() {
        let sk_opt = state.selected_node.and_then(|id| {
            state.scene.nodes.get(id).and_then(|n| match &n.data {
                NodeData::Sketch { sketch, .. } => Some((n.name.clone(), sketch.clone())),
                _ => None,
            })
        });
        if let Some((name, sk)) = sk_opt {
            let path: Vec<Vec3> = tool
                .sweep_curve_id
                .and_then(|cid| state.scene.nodes.get(cid))
                .and_then(|n| match &n.data {
                    NodeData::Curve { spline, .. } => Some(spline.sample(16)),
                    _ => None,
                })
                .unwrap_or_else(|| vec![
                    Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.3),
                    Vec3::new(0.0, 2.0, -0.3), Vec3::new(0.0, 3.0, 0.0),
                ]);
            match sweep_sketch_along_points(&sk, &path) {
                Ok(mesh) => spawn_cad_mesh(state, format!("{}_Sweep", name), mesh, "Swept 2D Sketch along 3D path"),
                Err(err) => state.set_status_message(format!("Sweep failed: {}", err)),
            }
        } else {
            state.set_status_message("Select a 2D Sketch node first");
        }
    }
}

pub(super) fn draw_pattern_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut tool.pattern_mode, PatternMode::Linear, "Linear Array");
        ui.selectable_value(&mut tool.pattern_mode, PatternMode::Circular, "Circular / Polar");
    });
    ui.separator();

    match tool.pattern_mode {
        PatternMode::Linear => {
            ui.add(egui::Slider::new(&mut tool.lin_count_x, 1..=16).text("X Count"));
            ui.add(egui::Slider::new(&mut tool.lin_spacing_x, 0.1..=10.0).text("X Spacing"));
            ui.add(egui::Slider::new(&mut tool.lin_count_y, 1..=16).text("Z Count"));
            ui.add(egui::Slider::new(&mut tool.lin_spacing_y, 0.1..=10.0).text("Z Spacing"));
            if ui.button("Generate Linear Pattern").clicked() {
                if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                    let res = linear_pattern_mesh(&mesh, Vec3::X, tool.lin_spacing_x, tool.lin_count_x, Vec3::Z, tool.lin_spacing_y, tool.lin_count_y);
                    spawn_cad_mesh(state, format!("{}_LinearPattern", name), res, "Generated Linear Pattern array");
                } else {
                    state.set_status_message("Select a solid mesh first");
                }
            }
        }
        PatternMode::Circular => {
            ui.add(egui::Slider::new(&mut tool.circ_count, 2..=36).text("Instances"));
            ui.add(egui::Slider::new(&mut tool.circ_angle_deg, 15.0..=360.0).text("Angle (deg)"));
            ui.horizontal(|ui| {
                ui.label("Axis:");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::X, "X");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::Y, "Y");
                ui.selectable_value(&mut tool.circ_axis, AxisChoice::Z, "Z");
            });
            ui.checkbox(&mut tool.circ_rotate_instances, "Rotate Instances Around Axis");
            if ui.button("Generate Circular Pattern").clicked() {
                if let Some((_, name, mesh)) = selected_mesh_clone(state) {
                    let res = circular_pattern_mesh(&mesh, Vec3::ZERO, tool.circ_axis.vec(), tool.circ_count, tool.circ_angle_deg, tool.circ_rotate_instances);
                    spawn_cad_mesh(state, format!("{}_CircularPattern", name), res, "Generated Circular Pattern array");
                } else {
                    state.set_status_message("Select a solid mesh first");
                }
            }
        }
    }
}

pub(super) fn draw_mirror_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.horizontal(|ui| {
        ui.label("Mirror Plane:");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::X, "YZ (X)");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::Y, "XZ (Y)");
        ui.selectable_value(&mut tool.mirror_axis, AxisChoice::Z, "XY (Z)");
    });
    ui.add(egui::Slider::new(&mut tool.mirror_offset, -10.0..=10.0).text("Plane Offset"));
    ui.checkbox(&mut tool.mirror_keep_original, "Keep Original Body");

    if ui.button("Mirror Selected Solid").clicked() {
        if let Some((id, name, mesh)) = selected_mesh_clone(state) {
            let n = tool.mirror_axis.vec();
            let mirrored = mirror_mesh_plane(&mesh, n * tool.mirror_offset, n);
            if tool.mirror_keep_original {
                spawn_cad_mesh(state, format!("{}_Mirrored", name), mirrored, "Mirrored solid body across plane");
            } else if let Some(node) = state.scene.nodes.get_mut(id) {
                if let NodeData::Mesh { base_mesh, cached_render_mesh, .. } = &mut node.data {
                    *base_mesh = mirrored;
                    *cached_render_mesh = None;
                    state.sync_gpu_meshes();
                    state.set_status_message("Mirrored solid body in-place");
                }
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}

pub(super) fn draw_shell_tab(ui: &mut egui::Ui, state: &mut AppState, tool: &mut CadToolsState) {
    ui.add(egui::Slider::new(&mut tool.shell_thickness, 0.005..=1.0).text("Wall Thickness"));
    ui.horizontal(|ui| {
        ui.label("Direction:");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Inward, "Inward");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Outward, "Outward");
        ui.selectable_value(&mut tool.shell_direction, ShellDirection::Centered, "Centered");
    });
    ui.checkbox(&mut tool.shell_miter, "Miter Corners");

    if ui.button("Shell / Hollow Selected Solid").clicked() {
        if let Some((_, name, mesh)) = selected_mesh_clone(state) {
            let settings = ShellSettings {
                thickness: tool.shell_thickness,
                direction: tool.shell_direction,
                open_faces: Vec::new(),
                miter_corners: tool.shell_miter,
            };
            match mesh.shell_solid(&settings) {
                Ok(shelled) => spawn_cad_mesh(state, format!("{}_Shell", name), shelled, "Created shelled solid body"),
                Err(err) => state.set_status_message(format!("Shell failed: {:?}", err)),
            }
        } else {
            state.set_status_message("Select a solid mesh first");
        }
    }
}
