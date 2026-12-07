//! Viewport Lighting, Camera & Precision Snapping controls extracted from `quick_controls.rs`.

use app::state::AppState;
use app::types::{AppProfile, InteractionMode, SnapTarget};
use app::ui::icons::{icon_button, icon_text_button, IconType};
use graph_engine::NodeData;

pub(super) fn draw_viewport_lighting_and_cad_controls(state: &mut AppState, ui: &mut egui::Ui) {
    // 5b. Two-Tier Viewport Lighting Selector (Modeling Rig vs. Scene Lights)
    egui::ComboBox::from_id_salt("quick_lighting_combo")
        .selected_text(match state.viewport_lighting {
            render_viewport::ViewportLightingMode::Auto => "Auto Light",
            render_viewport::ViewportLightingMode::Headlight => "1-Light",
            render_viewport::ViewportLightingMode::TwoLightRig => "2-Light Rig",
            render_viewport::ViewportLightingMode::SceneOnly => "Scene Lights",
        })
        .width(78.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut state.viewport_lighting,
                render_viewport::ViewportLightingMode::Auto,
                "Auto (Modeling -> Scene)",
            )
            .on_hover_text("Uses the 2-light camera modeling rig until a scene light is placed.");
            ui.selectable_value(
                &mut state.viewport_lighting,
                render_viewport::ViewportLightingMode::Headlight,
                "1-Light Camera Headlight",
            )
            .on_hover_text("Single directional light locked to the camera (Maya / Wings 3D style).");
            ui.selectable_value(
                &mut state.viewport_lighting,
                render_viewport::ViewportLightingMode::TwoLightRig,
                "2-Light Modeling Rig",
            )
            .on_hover_text("Key + opposite fill locked to camera so backfaces stay readable.");
            ui.selectable_value(
                &mut state.viewport_lighting,
                render_viewport::ViewportLightingMode::SceneOnly,
                "Scene Lights Only",
            )
            .on_hover_text("Evaluate only placed scene lights without modeling headlight fallback.");
        });

    if state.app_profile != AppProfile::Sculptor {
        // 6. Camera Mode Selector
        egui::ComboBox::from_id_salt("quick_camera_combo")
            .selected_text(if let Some(cam_id) = state.active_camera_node {
                state
                    .scene
                    .nodes
                    .get(cam_id)
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| "Camera".into())
            } else {
                "Free Orbit".into()
            })
            .width(80.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(state.active_camera_node.is_none(), "Free Orbit Viewport")
                    .clicked()
                {
                    state.active_camera_node = None;
                }
                for (node_id, node) in &state.scene.nodes {
                    if let NodeData::Camera { .. } = &node.data {
                        let is_cur = state.active_camera_node == Some(node_id);
                        if ui
                            .selectable_label(is_cur, format!("Camera: {}", node.name))
                            .clicked()
                        {
                            state.active_camera_node = Some(node_id);
                        }
                    }
                }
            });
    }

    // 7. Viewport Options (Wireframe, Grid)
    if icon_button(
        ui,
        IconType::Wireframe,
        state.show_wireframe,
        "Wireframe Overlay (Z)\nToggle wireframe cage overlay on all geometry.",
    )
    .clicked()
    {
        state.show_wireframe = !state.show_wireframe;
    }
    if icon_button(
        ui,
        IconType::Grid,
        state.show_grid,
        "Ground Grid\nToggle 3D world ground construction grid.",
    )
    .clicked()
    {
        state.show_grid = !state.show_grid;
    }

    // 8. Modeling-Only Surfacing & CAD Precision Snapping
    let show_cad_ribbon = matches!(
        state.app_profile,
        AppProfile::Cad | AppProfile::CompleteSuite
    ) && state.interaction_mode != InteractionMode::Sculpt;
    if show_cad_ribbon {
        if icon_text_button(
            ui,
            IconType::Combs,
            "Combs",
            state.show_curvature_combs,
            "Curvature Combs\nPorcupine analysis needles for G1/G2 continuity inspection.",
        )
        .clicked()
        {
            state.show_curvature_combs = !state.show_curvature_combs;
        }
        let wp_label = if state.workplane.is_active { "Plane [ON]" } else { "Plane" };
        if icon_text_button(
            ui,
            IconType::Workplane,
            wp_label,
            state.workplane.is_active,
            "CAD Workplane (Alt+W)\nAlign construction grid to selected face.",
        )
        .clicked()
        {
            app::commands::workplane::toggle_workplane_align(state);
        }
        if icon_text_button(
            ui,
            IconType::Symmetrize,
            "Mirror",
            false,
            "Symmetrize (Alt+X)\nMirror and weld geometry across the active CAD workplane.",
        )
        .clicked()
        {
            app::commands::workplane::symmetrize_active(state);
        }

        ui.separator();

        let snap_text = if state.snap_enabled { "Snap [ON]" } else { "Snap" };
        if icon_text_button(
            ui,
            IconType::Snap,
            snap_text,
            state.snap_enabled,
            "Snapping (Shift+Tab)\nSnap transformations to vertices, edge midpoints, face centers, or grid increments.",
        )
        .clicked()
        {
            state.snap_enabled = !state.snap_enabled;
        }

        egui::ComboBox::from_id_salt("quick_snap_step_combo")
            .selected_text(match state.snap_target {
                SnapTarget::Vertex => "Vert",
                SnapTarget::EdgeMidpoint => "Mid",
                SnapTarget::FaceCenter => "Face",
                SnapTarget::Perpendicular => "Perp",
                SnapTarget::Tangent => "Tangent",
                SnapTarget::ObjectCenter => "Object",
                SnapTarget::Grid => match state.grid_snap_size {
                    s if (s - 0.001).abs() < 1e-4 => "1mm",
                    s if (s - 0.005).abs() < 1e-4 => "5mm",
                    s if (s - 0.01).abs() < 1e-4 => "10mm",
                    s if (s - 0.0254).abs() < 1e-4 => "1in",
                    s if (s - 0.1).abs() < 1e-4 => "10cm",
                    s if (s - 1.0).abs() < 1e-4 => "1m",
                    _ => "Grid",
                },
            })
            .width(65.0)
            .show_ui(ui, |ui| {
                for (target, label) in [
                    (SnapTarget::Vertex, "Vertex (V)"),
                    (SnapTarget::EdgeMidpoint, "Edge Midpoint"),
                    (SnapTarget::FaceCenter, "Face Center"),
                    (SnapTarget::Perpendicular, "Perpendicular"),
                    (SnapTarget::Tangent, "Tangent"),
                    (SnapTarget::ObjectCenter, "Object Center"),
                ] {
                    if ui.selectable_label(state.snap_target == target, label).clicked() {
                        state.snap_target = target;
                        state.snap_enabled = true;
                    }
                }
                ui.separator();
                ui.label(egui::RichText::new("Grid Increment").small().weak());
                for (inc, label) in [
                    (0.001_f32, "1mm (0.001m)"),
                    (0.005, "5mm (0.005m)"),
                    (0.01, "10mm (0.01m)"),
                    (0.0254, "1in (0.0254m)"),
                    (0.1, "10cm (0.1m)"),
                    (1.0, "1m (1.0m)"),
                ] {
                    let active =
                        state.snap_target == SnapTarget::Grid && (state.grid_snap_size - inc).abs() < 1e-4;
                    if ui.selectable_label(active, label).clicked() {
                        state.snap_target = SnapTarget::Grid;
                        state.grid_snap_size = inc;
                        state.snap_enabled = true;
                    }
                }
            });

        let grid_lbl = state
            .camera
            .adaptive_grid_label_in_unit(state.unit_scale(), state.unit_suffix());
        ui.menu_button(
            format!("Unit: {} (Grid {})", state.unit_suffix(), grid_lbl),
            |ui| {
                for (lbl, u, snap_m) in [
                    ("Meters (m)", geo_kernel::UnitType::M, 0.1_f32),
                    ("Centimeters (cm)", geo_kernel::UnitType::Cm, 0.01),
                    ("Millimeters (mm)", geo_kernel::UnitType::Mm, 0.005),
                    ("Inches (in)", geo_kernel::UnitType::In, 0.0254),
                ] {
                    if ui.selectable_label(state.scene_unit == u, lbl).clicked() {
                        state.scene_unit = u;
                        state.grid_snap_size = snap_m;
                        ui.close_menu();
                    }
                }
            },
        );
        if ui
            .selectable_label(state.measure_tool.active, "Measure")
            .on_hover_text("2-Point Viewport Measure / Caliper Tape")
            .clicked()
        {
            state.measure_tool.active = !state.measure_tool.active;
        }
        if ui
            .selectable_label(state.section_cut.enabled, "Section")
            .on_hover_text("Live CAD Cross-Section Cut Inspection")
            .clicked()
        {
            app::ui::overlays::measure_overlay::toggle_section_cut(state);
        }
        let snap_surf_text = if state.live_surface_snap { "Surf [ON]" } else { "Surf" };
        if icon_text_button(
            ui,
            IconType::SurfaceSnap,
            snap_surf_text,
            state.live_surface_snap,
            "Live Surface Constraint: Projects geometry onto underlying reference hulls during transforms",
        )
        .clicked()
        {
            state.live_surface_snap = !state.live_surface_snap;
        }
    }
}
