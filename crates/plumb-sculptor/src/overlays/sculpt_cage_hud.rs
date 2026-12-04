//! Cage Deformer + Mesh Decal + Edge Flow HUD (v2.27.0).
//!
//! Floating panel with three sections:
//! - **Cage Deform**: bind high-res mesh to a coarse cage; deform and apply.
//! - **Mesh Decal**: stamp a disc decal projected onto the selected mesh surface.
//! - **Edge Flow**: even-space, straighten, relax, or slide edge loops.

use geo_kernel::{CageBinding, DecalSettings, EdgeFlowSettings};
use graph_engine::NodeData;
use app::state::AppState;

pub fn render(state: &mut AppState) {
    if !state.sculpt_cage_hud_active { return; }

    let mut close_hud = false;
    let mut op: Option<CageHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_cage_hud"))
        .fixed_pos(egui::pos2(40.0, 520.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(5, 20, 5, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(80, 220, 100, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(270.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("◈ CAGE / DECAL / EDGE FLOW")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(80, 220, 100)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(
                                    egui::RichText::new("✕").size(9.5).color(egui::Color32::GRAY),
                                ).frame(false)).on_hover_text("Close").clicked() {
                                    close_hud = true;
                                }
                            });
                        });
                        ui.separator();

                        // ── Section: Cage Deformer ─────────────────────────
                        ui.label(
                            egui::RichText::new("CAGE DEFORMER")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 220, 100)),
                        );
                        ui.add(egui::Label::new(
                            egui::RichText::new(
                                "Bind mesh to a coarse cage. Deform cage vertices\nand apply to propagate changes to the high-res mesh."
                            ).size(8.5).color(egui::Color32::GRAY),
                        ).wrap());

                        egui::Grid::new("cage_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.cage_deform_strength, 0.0..=1.0)
                                    .text(""));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Bind Cage").size(9.0))
                                .on_hover_text("Bind selected mesh to a cube cage")
                                .clicked()
                            { op = Some(CageHudOp::BindCage); }
                            if ui.button(egui::RichText::new("Apply Cage").size(9.0))
                                .on_hover_text("Apply current cage deformation to mesh")
                                .clicked()
                            { op = Some(CageHudOp::ApplyCage); }
                        });
                        ui.add_space(4.0);

                        // ── Section: Mesh Decal ────────────────────────────
                        ui.separator();
                        ui.label(
                            egui::RichText::new("MESH DECAL")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 220, 100)),
                        );

                        egui::Grid::new("decal_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Scale").size(9.0));
                                ui.add(egui::Slider::new(&mut state.decal_scale, 0.01..=2.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Depth").size(9.0));
                                ui.add(egui::Slider::new(&mut state.decal_depth, 0.0..=0.1)
                                    .step_by(0.001)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Segments").size(9.0));
                                ui.add(egui::Slider::new(&mut state.decal_segments, 3..=24)
                                    .text(""));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Stamp Decal").size(9.0))
                                .on_hover_text("Project a disc decal onto the mesh from above")
                                .clicked()
                            { op = Some(CageHudOp::StampDecal); }
                        });
                        ui.add_space(4.0);

                        // ── Section: Edge Flow ─────────────────────────────
                        ui.separator();
                        ui.label(
                            egui::RichText::new("EDGE FLOW")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(80, 220, 100)),
                        );

                        egui::Grid::new("flow_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.edge_flow_strength, 0.0..=1.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Relax iters").size(9.0));
                                ui.add(egui::Slider::new(&mut state.edge_flow_relax_iters, 1..=20)
                                    .text(""));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Even Space").size(9.0))
                                .on_hover_text("Even-space the first edge loop")
                                .clicked()
                            { op = Some(CageHudOp::EvenSpace); }
                            if ui.button(egui::RichText::new("Straighten").size(9.0))
                                .on_hover_text("Straighten the first edge loop")
                                .clicked()
                            { op = Some(CageHudOp::Straighten); }
                        });
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("Relax").size(9.0))
                                .on_hover_text("Relax edge loop flow")
                                .clicked()
                            { op = Some(CageHudOp::RelaxLoop); }
                            if ui.button(egui::RichText::new("Slide 0.3").size(9.0))
                                .on_hover_text("Slide loop forward by 0.3")
                                .clicked()
                            { op = Some(CageHudOp::SlideLoop); }
                        });
                    });
                });
        });

    if close_hud { state.sculpt_cage_hud_active = false; }

    if let Some(op) = op {
        execute_op(state, op);
    }
}

#[derive(Debug)]
enum CageHudOp {
    BindCage,
    ApplyCage,
    StampDecal,
    EvenSpace,
    Straighten,
    RelaxLoop,
    SlideLoop,
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let n = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { ref mut base_mesh, .. } = n.data else { return None };
    Some(base_mesh)
}

fn mark_dirty(state: &mut AppState) {
    if let Some(sel_id) = state.selected_node {
        if let Some(n) = state.scene.nodes.get_mut(sel_id) {
            n.is_dirty = true;
        }
    }
    state.sync_gpu_meshes();
    state.window.request_redraw();
}

fn execute_op(state: &mut AppState, op: CageHudOp) {
    match op {
        CageHudOp::BindCage => {
            let strength = state.cage_deform_strength;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for cage bind".to_string());
                return;
            };
            let cage = geo_kernel::Primitives::create_cube(1.5);
            let mut binding = CageBinding::bind(mesh, &cage);
            binding.strength = strength;
            let vc = binding.bound_vertex_count();
            state.set_status_message(format!("Cage bound: {vc} vertices mapped"));
        }
        CageHudOp::ApplyCage => {
            let strength = state.cage_deform_strength;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for cage apply".to_string());
                return;
            };
            // Demonstrate: bind to a slightly deformed cage and apply.
            let cage = geo_kernel::Primitives::create_cube(1.5);
            let mut binding = CageBinding::bind(mesh, &cage);
            binding.strength = strength;
            let mut deformed_cage = cage.clone();
            // Push top vertices up by 0.2.
            for v in deformed_cage.vertices.values_mut() {
                if v.position.y > 0.5 { v.position.y += 0.2; }
            }
            binding.apply(mesh, &deformed_cage);
            mark_dirty(state);
            state.set_status_message(format!("Cage deform applied (strength={strength:.2})"));
        }
        CageHudOp::StampDecal => {
            let scale = state.decal_scale;
            let depth = state.decal_depth;
            let segs = state.decal_segments;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for decal".to_string());
                return;
            };
            let (_, bb_max) = mesh.bounding_box();
            let settings = DecalSettings {
                origin: core_math::Vec3::new(0.0, bb_max.y + 0.5, 0.0),
                normal: core_math::Vec3::new(0.0, -1.0, 0.0),
                scale,
                depth,
                max_miss_dist: 5.0,
                facing_threshold: 0.0,
            };
            let decal = geo_kernel::Mesh::create_disc_decal(1.0, segs);
            let result = mesh.project_decal(&decal, &settings);
            let pc = result.projected_count;
            let fc = result.fallback_count;
            state.set_status_message(format!(
                "Decal stamped: {pc} projected, {fc} fallback"
            ));
        }
        CageHudOp::EvenSpace => {
            let strength = state.edge_flow_strength;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for edge flow".to_string());
                return;
            };
            let Some(hek) = mesh.half_edges.keys().next() else {
                state.set_status_message("No edges found".to_string());
                return;
            };
            let settings = EdgeFlowSettings { strength, relax_iterations: 1 };
            let moved = mesh.even_space_loop(hek, &settings);
            mark_dirty(state);
            state.set_status_message(format!("Even space: {moved} vertices repositioned"));
        }
        CageHudOp::Straighten => {
            let strength = state.edge_flow_strength;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected".to_string());
                return;
            };
            let Some(hek) = mesh.half_edges.keys().next() else {
                state.set_status_message("No edges found".to_string());
                return;
            };
            let settings = EdgeFlowSettings { strength, relax_iterations: 1 };
            let moved = mesh.straighten_loop(hek, &settings);
            mark_dirty(state);
            state.set_status_message(format!("Straighten: {moved} vertices aligned"));
        }
        CageHudOp::RelaxLoop => {
            let strength = state.edge_flow_strength;
            let iters = state.edge_flow_relax_iters;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected".to_string());
                return;
            };
            let Some(hek) = mesh.half_edges.keys().next() else {
                state.set_status_message("No edges found".to_string());
                return;
            };
            let settings = EdgeFlowSettings { strength, relax_iterations: iters };
            let moved = mesh.relax_loop(hek, &settings);
            mark_dirty(state);
            state.set_status_message(format!("Relax: {moved} vertices smoothed ({iters} iters)"));
        }
        CageHudOp::SlideLoop => {
            let strength = state.edge_flow_strength;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected".to_string());
                return;
            };
            let Some(hek) = mesh.half_edges.keys().next() else {
                state.set_status_message("No edges found".to_string());
                return;
            };
            let settings = EdgeFlowSettings { strength, relax_iterations: 1 };
            let moved = mesh.slide_loop(hek, 0.3, &settings);
            mark_dirty(state);
            state.set_status_message(format!("Slide: {moved} edges slid by 0.3"));
        }
    }
}
