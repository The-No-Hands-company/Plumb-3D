use graph_engine::NodeData;
use render_viewport::{GizmoMode, TransformOrientation, ViewportShadingMode};

use app::state::AppState;
use app::types::*;
use app::ui::icons::{icon_button, icon_text_button, IconType};

/// Dedicated Viewport Ribbon Header Bar (Blender 4.x / Plasticity / Unreal Engine layout)
pub fn draw_quick_controls(state: &mut AppState, ui: &mut egui::Ui) {
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    ui.horizontal(|ui| {
        // Dedicated right-anchored panel and HUD toggles (never overlap tools)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .selectable_label(state.show_inspector, "Inspector")
                .on_hover_text("Property & Engineering Inspector Panel (N)")
                .clicked()
            {
                state.show_inspector = !state.show_inspector;
            }

            if ui
                .selectable_label(state.show_outliner, "Outliner")
                .on_hover_text("Scene Hierarchy Tree Outliner")
                .clicked()
            {
                state.show_outliner = !state.show_outliner;
            }

            if ui
                .selectable_label(state.show_viewport_hud, "HUD")
                .on_hover_text("Viewport Scene Statistics Heads-Up Display")
                .clicked()
            {
                state.show_viewport_hud = !state.show_viewport_hud;
            }

            if ui
                .selectable_label(state.show_left_toolbar, "Tools")
                .on_hover_text("Left Viewport Tool Strip (T)")
                .clicked()
            {
                state.show_left_toolbar = !state.show_left_toolbar;
            }

            ui.separator();

            // Main Viewport ribbon controls with horizontal scroll overflow protection
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                egui::ScrollArea::horizontal()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // 1. Interaction Mode Switcher
                            ui.label(
                                egui::RichText::new("MODE:")
                                    .small()
                                    .strong()
                                    .color(tokens.text_muted),
                            );
                            if ui
                                .selectable_label(state.interaction_mode == InteractionMode::Object, "Object")
                                .on_hover_text("Object Mode (Tab)\nTransform, select, and organize complete objects, lights, and cameras.")
                                .clicked()
                            {
                                state.interaction_mode = InteractionMode::Object;
                            }
                            if state.app_profile != AppProfile::Sculptor {
                                if ui
                                    .selectable_label(state.interaction_mode == InteractionMode::Edit, "Edit")
                                    .on_hover_text("Edit Mode (Tab)\nDirectly edit mesh geometry: vertices, edges, and faces.")
                                    .clicked()
                                {
                                    state.interaction_mode = InteractionMode::Edit;
                                }
                            }
                            if state.app_profile != AppProfile::Modeler {
                                if ui
                                    .selectable_label(state.interaction_mode == InteractionMode::Sculpt, "Sculpt")
                                    .on_hover_text("Digital Sculpting Mode\nOrganic clay modeling, dynamic topology, multi-res Catmull-Clark, and surface details.")
                                    .clicked()
                                {
                                    state.interaction_mode = InteractionMode::Sculpt;
                                    state.show_wireframe = false;
                                    state.viewport_shading = ViewportShadingMode::MatCapClay;
                                }
                            }
                            if state.app_profile != AppProfile::Sculptor {
                                if ui
                                    .selectable_label(state.interaction_mode == InteractionMode::CurveEdit, "Curve")
                                    .on_hover_text("Curve Edit Mode\nManipulate 3D Bézier curves and splines.")
                                    .clicked()
                                {
                                    state.interaction_mode = InteractionMode::CurveEdit;
                                }
                                if matches!(state.app_profile, AppProfile::Cad | AppProfile::CompleteSuite)
                                    && ui
                                        .selectable_label(state.interaction_mode == InteractionMode::Sketch, "Sketch")
                                        .on_hover_text("CAD Sketcher Mode (Shift+Space)\nDraw 2D parametric geometry with geometric constraints.")
                                        .clicked()
                                {
                                    state.interaction_mode = InteractionMode::Sketch;
                                }
                            }

                            ui.separator();

                            // 2. Mode Context Strip
                            if state.interaction_mode == InteractionMode::Sculpt {
                                // Active Brush Selector
                                egui::ComboBox::from_id_salt("quick_sculpt_brush_combo")
                                    .selected_text(match state.sculpt_settings.brush {
                                        geo_kernel::SculptBrush::Draw => "Draw",
                                        geo_kernel::SculptBrush::Clay => "Clay",
                                        geo_kernel::SculptBrush::ClayBuildup => "Buildup",
                                        geo_kernel::SculptBrush::Smooth => "Smooth",
                                        geo_kernel::SculptBrush::Inflate => "Inflate",
                                        geo_kernel::SculptBrush::Flatten => "Flatten",
                                        geo_kernel::SculptBrush::Scrape => "Scrape",
                                        geo_kernel::SculptBrush::Polish => "Polish",
                                        geo_kernel::SculptBrush::Grab => "Grab",
                                        geo_kernel::SculptBrush::Pinch => "Pinch",
                                        geo_kernel::SculptBrush::Crease => "Crease",
                                        geo_kernel::SculptBrush::SnakeHook => "Snake",
                                        geo_kernel::SculptBrush::Blob => "Blob",
                                        geo_kernel::SculptBrush::ElasticMove => "Elastic",
                                        geo_kernel::SculptBrush::ClayStrips => "Strips",
                                        geo_kernel::SculptBrush::SlideRelax => "Relax",
                                        geo_kernel::SculptBrush::Twist => "Twist",
                                        geo_kernel::SculptBrush::Nudge => "Nudge",
                                        geo_kernel::SculptBrush::Layer => "Layer",
                                        geo_kernel::SculptBrush::Thumb => "Thumb",
                                        geo_kernel::SculptBrush::Fill => "Fill",
                                        geo_kernel::SculptBrush::MultiPlaneScrape => "MultiScrape",
                                        geo_kernel::SculptBrush::DrawSharp => "DrawSharp",
                                        geo_kernel::SculptBrush::DisplaceNoise => "Noise",
                                        geo_kernel::SculptBrush::Fairing => "Fairing",
                                        geo_kernel::SculptBrush::Vortex => "Vortex",
                                        geo_kernel::SculptBrush::Chisel => "Chisel",
                                        geo_kernel::SculptBrush::Ridge => "Ridge",
                                        geo_kernel::SculptBrush::Terrace => "Terrace",
                                        geo_kernel::SculptBrush::Magnet => "Magnet",
                                        geo_kernel::SculptBrush::Peaks => "Peaks",
                                        geo_kernel::SculptBrush::Crumple => "Crumple",
                                        geo_kernel::SculptBrush::PlanarFacet => "Planar",
                                        geo_kernel::SculptBrush::Wave => "Wave",
                                        geo_kernel::SculptBrush::Rake => "Rake",
                                        geo_kernel::SculptBrush::Spherize => "Spherize",
                                        geo_kernel::SculptBrush::Scales => "Scales",
                                        geo_kernel::SculptBrush::Trench => "Trench",
                                        geo_kernel::SculptBrush::Chamfer => "Chamfer",
                                        geo_kernel::SculptBrush::Pore => "Pore",
                                        _ => "Sculpt",
                                    })
                                    .width(80.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Draw, "Draw [D]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Clay, "Clay [C]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::ClayBuildup, "Clay Buildup [B]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Smooth, "Smooth [Shift]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Inflate, "Inflate [I]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Flatten, "Flatten [F]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Scrape, "Scrape [S]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Polish, "Polish [P]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Grab, "Grab [G]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Pinch, "Pinch");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Crease, "Crease");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::SnakeHook, "Snake [K]");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Blob, "Blob");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::ElasticMove, "Elastic Move");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::ClayStrips, "Clay Strips");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::SlideRelax, "Slide Relax");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Twist, "Twist");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Nudge, "Nudge");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Layer, "Layer");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Thumb, "Thumb");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Fill, "Fill");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::MultiPlaneScrape, "Multi-Plane Scrape");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::DrawSharp, "Draw Sharp");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::DisplaceNoise, "Displace Noise");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Fairing, "Fairing (Taubin)");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Vortex, "Vortex Spiral");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Chisel, "Chisel Groove");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Ridge, "Ridge Crest");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Terrace, "Terrace");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Magnet, "Magnet Pull");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Peaks, "Peaks Contrast");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Crumple, "Crumple");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::PlanarFacet, "Planar Facet");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Wave, "Wave Ripple");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Rake, "Rake Striations");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Spherize, "Spherize");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Scales, "Scales Shingle");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Trench, "Trench Rim");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Cloth, "Cloth");
                                        ui.selectable_value(&mut state.sculpt_settings.brush, geo_kernel::SculptBrush::Mask, "Mask [M]");
                                    });

                                ui.separator();

                                ui.label(egui::RichText::new("R:").small().strong().color(egui::Color32::from_rgb(140, 150, 170)));
                                ui.add(egui::DragValue::new(&mut state.sculpt_settings.radius).speed(0.02).range(0.05..=3.0))
                                    .on_hover_text("Brush Radius (Bracket keys [ / ])");

                                ui.label(egui::RichText::new("S:").small().strong().color(egui::Color32::from_rgb(140, 150, 170)));
                                ui.add(egui::DragValue::new(&mut state.sculpt_settings.strength).speed(0.01).range(0.01..=2.0))
                                    .on_hover_text("Brush Strength (- / + keys)");

                                let inv_lbl = if state.sculpt_settings.invert { "[-] Invert" } else { "[+] Add" };
                                ui.toggle_value(&mut state.sculpt_settings.invert, inv_lbl)
                                    .on_hover_text("Invert Stroke (Hold Ctrl)");
                                ui.toggle_value(&mut state.sculpt_settings.automask_backface, "BF")
                                    .on_hover_text("Backface Automasking");
                                ui.toggle_value(&mut state.sculpt_settings.automask_cavity, "CAV")
                                    .on_hover_text("Cavity Automasking (protect concave crevices)");

                                ui.separator();

                                ui.label(egui::RichText::new("SYM:").small().strong().color(egui::Color32::from_rgb(140, 150, 170)));
                                ui.toggle_value(&mut state.sculpt_symmetry_x, "X")
                                    .on_hover_text("Mirror Symmetry along X-axis (Toggle X key)");
                                ui.toggle_value(&mut state.sculpt_symmetry_y, "Y")
                                    .on_hover_text("Mirror Symmetry along Y-axis");
                                ui.toggle_value(&mut state.sculpt_symmetry_z, "Z")
                                    .on_hover_text("Mirror Symmetry along Z-axis");

                                ui.separator();

                                let dyn_lbl = if state.dyntopo.enabled { "DynTopo [ON]" } else { "DynTopo [OFF]" };
                                ui.toggle_value(&mut state.dyntopo.enabled, dyn_lbl)
                                    .on_hover_text("Live Dynamic Topology (DynTopo)\nReal-time triangle decimation & subdivision during stroke.");
                                ui.toggle_value(&mut state.show_wireframe, "WF")
                                    .on_hover_text("Optional Wireframe Overlay in Sculpt Mode");
                                if ui.small_button("Sphere").on_hover_text("Reset sculpt canvas to Clay Sphere (no wireframe)").clicked() {
                                    state.scene.nodes.clear();
                                    let id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                                        "DigitalClay",
                                        core_math::Transform::IDENTITY,
                                        geo_kernel::Primitives::create_clay_sphere(1.5, 4),
                                    ));
                                    state.selected_node = Some(id);
                                    state.viewport_shading = render_viewport::ViewportShadingMode::MatCapClay;
                                    state.show_wireframe = false;
                                    state.sync_gpu_meshes();
                                }
                                if ui.small_button("PlumbBob").on_hover_text("Reset sculpt canvas to Plumb Bob (no wireframe)").clicked() {
                                    state.scene.nodes.clear();
                                    let id = state.scene.add_node(graph_engine::SceneNode::new_mesh(
                                        "PlumbBobClay",
                                        core_math::Transform::IDENTITY,
                                        geo_kernel::Primitives::create_plumb_bob_detailed(32),
                                    ));
                                    state.selected_node = Some(id);
                                    state.viewport_shading = render_viewport::ViewportShadingMode::MatCapClay;
                                    state.show_wireframe = false;
                                    state.sync_gpu_meshes();
                                }

                                ui.separator();

                                // Live Poly Count Readout (ZBrush / SculptForge style)
                                let mut poly_info = None;
                                if let Some(sel_id) = state.selected_node {
                                    if let Some(node) = state.scene.nodes.get(sel_id) {
                                        if let graph_engine::NodeData::Mesh { base_mesh, .. } = &node.data {
                                            poly_info = Some((base_mesh.vertices.len(), base_mesh.faces.len()));
                                        }
                                    }
                                }
                                if let Some((v, f)) = poly_info {
                                    let v_str = if v >= 1000 { format!("{:.1}k", v as f32 / 1000.0) } else { format!("{}", v) };
                                    let f_str = if f >= 1000 { format!("{:.1}k", f as f32 / 1000.0) } else { format!("{}", f) };
                                    ui.label(
                                        egui::RichText::new(format!("{}V | {}F", v_str, f_str))
                                            .size(11.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(160, 205, 250)),
                                    ).on_hover_text(format!("Active Clay Mesh Statistics:\nVertices: {}\nPolygons: {}", v, f));
                                }

                                ui.separator();
                            } else {
                                // Sub-Element Level (in Edit Mode)
                                if state.interaction_mode == InteractionMode::Edit {
                                    if icon_text_button(
                                        ui,
                                        IconType::Vertex,
                                        "Vert (1)",
                                        state.sub_element_level == SubElementLevel::Vertex,
                                        "Vertex Select (1)\nSelect and manipulate individual mesh vertices.",
                                    )
                                    .clicked()
                                    {
                                        state.sub_element_level = SubElementLevel::Vertex;
                                    }
                                    if icon_text_button(
                                        ui,
                                        IconType::Edge,
                                        "Edge (2)",
                                        state.sub_element_level == SubElementLevel::Edge,
                                        "Edge Select (2)\nSelect and manipulate polygon boundary edges.",
                                    )
                                    .clicked()
                                    {
                                        state.sub_element_level = SubElementLevel::Edge;
                                    }
                                    if icon_text_button(
                                        ui,
                                        IconType::Face,
                                        "Face (3)",
                                        state.sub_element_level == SubElementLevel::Face,
                                        "Face Select (3)\nSelect and manipulate polygonal surface faces.",
                                    )
                                    .clicked()
                                    {
                                        state.sub_element_level = SubElementLevel::Face;
                                    }
                                    ui.separator();
                                }

                                // Transform Tool Vector Icon Buttons (Translate, Rotate, Scale)
                                if icon_button(
                                    ui,
                                    IconType::Translate,
                                    state.gizmo.mode == GizmoMode::Translate,
                                    "Move / Translate Tool (W)\nTranslate selection along X, Y, Z axes.",
                                )
                                .clicked()
                                {
                                    state.gizmo.mode = GizmoMode::Translate;
                                }
                                if icon_button(
                                    ui,
                                    IconType::Rotate,
                                    state.gizmo.mode == GizmoMode::Rotate,
                                    "Rotate Tool (E)\nRotate selection around pivot point.",
                                )
                                .clicked()
                                {
                                    state.gizmo.mode = GizmoMode::Rotate;
                                }
                                if icon_button(
                                    ui,
                                    IconType::Scale,
                                    state.gizmo.mode == GizmoMode::Scale,
                                    "Scale Tool (R)\nScale selection relative to pivot point.",
                                )
                                .clicked()
                                {
                                    state.gizmo.mode = GizmoMode::Scale;
                                }

                                // Orientation Space Dropdown Pill
                                egui::ComboBox::from_id_salt("quick_orientation_combo")
                                    .selected_text(match state.transform_orientation {
                                        TransformOrientation::Global => "Global",
                                        TransformOrientation::Local => "Local",
                                        TransformOrientation::Normal => "Normal",
                                        TransformOrientation::View => "View",
                                    })
                                    .width(65.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut state.transform_orientation, TransformOrientation::Global, "Global");
                                        ui.selectable_value(&mut state.transform_orientation, TransformOrientation::Local, "Local");
                                        ui.selectable_value(&mut state.transform_orientation, TransformOrientation::Normal, "Normal");
                                        ui.selectable_value(&mut state.transform_orientation, TransformOrientation::View, "View");
                                    });

                                ui.separator();
                            }

                            // 5. Viewport Shading Dropdown Pill
                            egui::ComboBox::from_id_salt("quick_shading_combo")
                                .selected_text(match state.viewport_shading {
                                    ViewportShadingMode::Studio => "Studio",
                                    ViewportShadingMode::Pbr => "PBR",
                                    ViewportShadingMode::MatCapRedWax => "Red Wax",
                                    ViewportShadingMode::MatCapClay => "Clay",
                                    ViewportShadingMode::MatCapChrome => "Chrome",
                                    ViewportShadingMode::NormalInspection => "Normals",
                                    ViewportShadingMode::Zebra => "Zebra",
                                    ViewportShadingMode::GaussianCurvature => "Gaussian Curv",
                                    ViewportShadingMode::MeanCurvature => "Mean Curv",
                                    ViewportShadingMode::Rendered => "Rendered",
                                })
                                .width(70.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::Studio, "Studio");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::Pbr, "PBR Materials");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::MatCapRedWax, "MatCap Red Wax");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::MatCapClay, "MatCap Clay");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::MatCapChrome, "MatCap Chrome");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::NormalInspection, "Normals Inspection");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::Zebra, "Zebra Surfacing");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::GaussianCurvature, "Gaussian Curvature Heatmap");
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::MeanCurvature, "Mean Curvature Heatmap");
                                    ui.separator();
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::Rendered, "Rendered (Live RT)");
                                });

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
                                    state.scene.nodes.get(cam_id).map(|n| n.name.clone()).unwrap_or_else(|| "Camera".into())
                                } else {
                                    "Free Orbit".into()
                                })
                                .width(80.0)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(state.active_camera_node.is_none(), "Free Orbit Viewport").clicked() {
                                        state.active_camera_node = None;
                                    }
                                    for (node_id, node) in &state.scene.nodes {
                                        if let NodeData::Camera { .. } = &node.data {
                                            let is_cur = state.active_camera_node == Some(node_id);
                                            if ui.selectable_label(is_cur, format!("Camera: {}", node.name)).clicked() {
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
                            // Keep beginner/general Modeler ribbon clean; show Combs/Plane/Surf in CAD Precision or CompleteSuite.
                            let show_cad_ribbon = state.interaction_mode != InteractionMode::Sculpt
                                && (state.app_profile == AppProfile::CompleteSuite
                                    || state.current_workspace
                                        == app::ui::workspaces::WorkspaceTemplate::CadPrecision);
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

                                // Snapping Controls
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
                                        if ui.selectable_label(state.snap_target == SnapTarget::Vertex, "Vertex (V)").clicked() {
                                            state.snap_target = SnapTarget::Vertex;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::EdgeMidpoint, "Edge Midpoint").clicked() {
                                            state.snap_target = SnapTarget::EdgeMidpoint;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::FaceCenter, "Face Center").clicked() {
                                            state.snap_target = SnapTarget::FaceCenter;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Perpendicular, "Perpendicular").clicked() {
                                            state.snap_target = SnapTarget::Perpendicular;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Tangent, "Tangent").clicked() {
                                            state.snap_target = SnapTarget::Tangent;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::ObjectCenter, "Object Center").clicked() {
                                            state.snap_target = SnapTarget::ObjectCenter;
                                            state.snap_enabled = true;
                                        }
                                        ui.separator();
                                        ui.label(egui::RichText::new("Grid Increment").small().weak());
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 0.001).abs() < 1e-4, "1mm (0.001m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 0.001;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 0.005).abs() < 1e-4, "5mm (0.005m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 0.005;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 0.01).abs() < 1e-4, "10mm (0.01m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 0.01;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 0.0254).abs() < 1e-4, "1in (0.0254m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 0.0254;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 0.1).abs() < 1e-4, "10cm (0.1m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 0.1;
                                            state.snap_enabled = true;
                                        }
                                        if ui.selectable_label(state.snap_target == SnapTarget::Grid && (state.grid_snap_size - 1.0).abs() < 1e-4, "1m (1.0m)").clicked() {
                                            state.snap_target = SnapTarget::Grid;
                                            state.grid_snap_size = 1.0;
                                            state.snap_enabled = true;
                                        }
                                    });

                                // Global Scene Unit Selector & Precision Inspection Toggles
                                let grid_lbl = state
                                    .camera
                                    .adaptive_grid_label_in_unit(state.unit_scale(), state.unit_suffix());
                                ui.menu_button(format!("Unit: {} (Grid {})", state.unit_suffix(), grid_lbl), |ui| {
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
                                });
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

                                // Live Surface Snapping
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
                        });
                    });
            });
        });
    });
}
