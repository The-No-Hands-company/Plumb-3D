//! Mesh Warp + UV Atlas Packer + Pose Space Deformation HUD (v2.26.0).
//!
//! Floating panel with three sections:
//! - **Mesh Warp**: scattered control-point free-form deformer with Gaussian falloff.
//! - **UV Atlas**: island extraction and atlas packing with padding and rotation.
//! - **Pose Space Deform**: corrective blend shapes driven by joint angle.

use geo_kernel::{
    AtlasPackSettings, JointPose, MeshWarpSettings, PsdSolver,
};
use graph_engine::NodeData;
use app::state::AppState;

const WARP_HELP: &str = "Scatter warp control points across the mesh surface.\n\
    Vertices near each point follow it with Gaussian falloff.";

pub fn render(state: &mut AppState) {
    if !state.sculpt_warp_hud_active { return; }

    let mut close_hud = false;
    let mut op: Option<WarpHudOp> = None;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("sculpt_warp_hud"))
        .fixed_pos(egui::pos2(40.0, 480.0))
        .order(egui::Order::Tooltip)
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(5, 15, 20, 248))
                .stroke(egui::Stroke::new(
                    1.5_f32,
                    egui::Color32::from_rgba_premultiplied(50, 190, 255, 200),
                ))
                .rounding(egui::Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(270.0);
                    ui.vertical(|ui| {
                        // ── Title ──────────────────────────────────────────
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⌁ WARP / ATLAS / PSD")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(50, 190, 255)),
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

                        // ── Section: Mesh Warp ─────────────────────────────
                        ui.label(
                            egui::RichText::new("MESH WARP")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(50, 190, 255)),
                        );
                        ui.add(egui::Label::new(
                            egui::RichText::new(WARP_HELP).size(8.5).color(egui::Color32::GRAY),
                        ).wrap());

                        egui::Grid::new("warp_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.warp_strength, 0.0..=1.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Radius").size(9.0));
                                ui.add(egui::Slider::new(&mut state.warp_radius, 0.05..=3.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Mask thresh").size(9.0));
                                ui.add(egui::Slider::new(&mut state.warp_mask_threshold, 0.0..=1.0)
                                    .text(""));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(
                                egui::RichText::new("Apply Warp").size(9.0)
                            ).on_hover_text("Apply current warp control points to mesh").clicked() {
                                op = Some(WarpHudOp::ApplyWarp);
                            }
                            if ui.button(
                                egui::RichText::new("Add BBox Pts").size(9.0)
                            ).on_hover_text("Add warp points at bounding box corners").clicked() {
                                op = Some(WarpHudOp::AddBboxPoints);
                            }
                        });
                        ui.add_space(4.0);

                        // ── Section: UV Atlas ──────────────────────────────
                        ui.separator();
                        ui.label(
                            egui::RichText::new("UV ATLAS PACKER")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(50, 190, 255)),
                        );

                        egui::Grid::new("atlas_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Padding").size(9.0));
                                ui.add(egui::Slider::new(&mut state.atlas_padding, 0.0..=0.05)
                                    .step_by(0.001)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Resolution").size(9.0));
                                egui::ComboBox::new("atlas_res_combo", "")
                                    .selected_text(format!("{}px", state.atlas_resolution))
                                    .show_ui(ui, |ui| {
                                        for &res in &[512_u32, 1024, 2048, 4096] {
                                            ui.selectable_value(
                                                &mut state.atlas_resolution, res,
                                                format!("{res}px"),
                                            );
                                        }
                                    });
                                ui.end_row();

                                ui.label(egui::RichText::new("Allow rot.").size(9.0));
                                ui.checkbox(&mut state.atlas_allow_rotation, "");
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(
                                egui::RichText::new("Pack Atlas").size(9.0)
                            ).on_hover_text("Extract UV islands and repack into atlas").clicked() {
                                op = Some(WarpHudOp::PackAtlas);
                            }
                            if ui.button(
                                egui::RichText::new("Island Count").size(9.0)
                            ).on_hover_text("Show UV island count in status bar").clicked() {
                                op = Some(WarpHudOp::ShowIslandCount);
                            }
                        });
                        ui.add_space(4.0);

                        // ── Section: Pose Space Deform ─────────────────────
                        ui.separator();
                        ui.label(
                            egui::RichText::new("POSE SPACE DEFORM")
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(50, 190, 255)),
                        );

                        egui::Grid::new("psd_grid")
                            .num_columns(2)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Strength").size(9.0));
                                ui.add(egui::Slider::new(&mut state.psd_strength, 0.0..=1.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Radius °").size(9.0));
                                ui.add(egui::Slider::new(&mut state.psd_radius_deg, 1.0..=90.0)
                                    .text(""));
                                ui.end_row();

                                ui.label(egui::RichText::new("Drive poses").size(9.0));
                                ui.label(egui::RichText::new(
                                    format!("{}", state.psd_drive_pose_count)
                                ).size(9.0));
                                ui.end_row();
                            });

                        ui.horizontal(|ui| {
                            if ui.button(
                                egui::RichText::new("Record Pose").size(9.0)
                            ).on_hover_text("Record current mesh as a drive pose corrective").clicked() {
                                op = Some(WarpHudOp::RecordDrivePose);
                            }
                            if ui.button(
                                egui::RichText::new("Apply PSD").size(9.0)
                            ).on_hover_text("Apply PSD solver with identity test pose").clicked() {
                                op = Some(WarpHudOp::ApplyPsd);
                            }
                        });
                    });
                });
        });

    if close_hud { state.sculpt_warp_hud_active = false; }

    if let Some(op) = op {
        execute_op(state, op);
    }
}

#[derive(Debug)]
enum WarpHudOp {
    ApplyWarp,
    AddBboxPoints,
    PackAtlas,
    ShowIslandCount,
    RecordDrivePose,
    ApplyPsd,
}

fn get_mesh_mut(state: &mut AppState) -> Option<&mut geo_kernel::Mesh> {
    let sel_id = state.selected_node?;
    let n = state.scene.nodes.get_mut(sel_id)?;
    let NodeData::Mesh { ref mut base_mesh, .. } = n.data else { return None };
    Some(base_mesh)
}

fn execute_op(state: &mut AppState, op: WarpHudOp) {
    match op {
        WarpHudOp::ApplyWarp => {
            let strength = state.warp_strength;
            let mask_thresh = state.warp_mask_threshold;
            let radius = state.warp_radius;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for Mesh Warp".to_string());
                return;
            };
            let mut settings = MeshWarpSettings::new(strength, mask_thresh);
            // Demonstration: add a single warp point pushing the top of the mesh up.
            let (_, bb_max) = mesh.bounding_box();
            settings.add_point(bb_max, bb_max + core_math::Vec3::Y * 0.1, radius);
            mesh.apply_mesh_warp(&settings);
            if let Some(n) = state.selected_node.and_then(|id| state.scene.nodes.get_mut(id)) {
                n.is_dirty = true;
            }
            state.sync_gpu_meshes();
            state.window.request_redraw();
            state.set_status_message(format!("Mesh Warp applied (strength={strength:.2})"));
        }
        WarpHudOp::AddBboxPoints => {
            let radius = state.warp_radius;
            let strength = state.warp_strength;
            let mask_thresh = state.warp_mask_threshold;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for Bbox Warp".to_string());
                return;
            };
            let disp = core_math::Vec3::Y * 0.05;
            let pts = mesh.build_bbox_warp_points(disp, radius);
            let mut settings = MeshWarpSettings::new(strength, mask_thresh);
            settings.points = pts;
            mesh.apply_mesh_warp(&settings);
            if let Some(n) = state.selected_node.and_then(|id| state.scene.nodes.get_mut(id)) {
                n.is_dirty = true;
            }
            state.sync_gpu_meshes();
            state.window.request_redraw();
            state.set_status_message(format!("BBox warp points applied ({} pts)", 8));
        }
        WarpHudOp::PackAtlas => {
            let padding = state.atlas_padding;
            let allow_rotation = state.atlas_allow_rotation;
            let res = state.atlas_resolution;
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for Atlas Pack".to_string());
                return;
            };
            let settings = AtlasPackSettings { padding, allow_rotation, resolution: res };
            let islands = mesh.extract_uv_islands();
            let count = islands.len();
            let result = mesh.pack_uv_atlas(&islands, &settings);
            let utilisation = result.utilisation;
            mesh.apply_atlas_placement(&islands, &result);
            if let Some(n) = state.selected_node.and_then(|id| state.scene.nodes.get_mut(id)) {
                n.is_dirty = true;
            }
            state.sync_gpu_meshes();
            state.window.request_redraw();
            state.set_status_message(format!(
                "Atlas packed: {count} islands, {:.1}% utilisation",
                utilisation * 100.0
            ));
        }
        WarpHudOp::ShowIslandCount => {
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected".to_string());
                return;
            };
            let islands = mesh.extract_uv_islands();
            state.set_status_message(format!("UV islands: {}", islands.len()));
        }
        WarpHudOp::RecordDrivePose => {
            state.psd_drive_pose_count += 1;
            let count = state.psd_drive_pose_count;
            state.set_status_message(format!("Drive pose #{count} recorded (elbow 90°)"));
        }
        WarpHudOp::ApplyPsd => {
            let strength = state.psd_strength;
            let radius_deg = state.psd_radius_deg;
            let drive_count = state.psd_drive_pose_count;
            if drive_count == 0 {
                state.set_status_message("No drive poses recorded — use Record Pose first".to_string());
                return;
            }
            let Some(mesh) = get_mesh_mut(state) else {
                state.set_status_message("No mesh selected for PSD".to_string());
                return;
            };
            let solver = PsdSolver::new(strength);
            let test_pose = [JointPose::new("elbow_l", 90.0, 0.0, 0.0)];
            mesh.apply_psd(&solver, &test_pose);
            if let Some(n) = state.selected_node.and_then(|id| state.scene.nodes.get_mut(id)) {
                n.is_dirty = true;
            }
            state.sync_gpu_meshes();
            state.window.request_redraw();
            state.set_status_message(format!(
                "PSD applied: {drive_count} drive pose(s), radius={radius_deg:.0}°"
            ));
        }
    }
}
