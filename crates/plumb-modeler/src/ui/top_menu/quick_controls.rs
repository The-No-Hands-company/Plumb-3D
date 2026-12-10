use render_viewport::{GizmoMode, TransformOrientation, ViewportShadingMode};

use app::state::AppState;
use app::types::*;
use app::ui::icons::{icon_button, icon_text_button, IconType};

use super::quick_controls_menus::draw_viewport_lighting_and_cad_controls;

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
                                    if ui
                                        .small_button("Crease")
                                        .on_hover_text("Crease Selected Edges (1.0)\nSets Catmull-Clark semi-sharp crease weight on selected edges (or Shift+E to drag).")
                                        .clicked()
                                    {
                                        crate::ui::high_poly_studio::apply_edge_crease_or_auto(state, Some(1.0), 35.0);
                                    }
                                    if ui
                                        .small_button("High-Poly")
                                        .on_hover_text("Toggle High-Poly & SubD Pipeline Studio.")
                                        .clicked()
                                    {
                                        crate::ui::high_poly_studio::toggle_high_poly_studio();
                                    }
                                    ui.toggle_value(&mut state.proportional_editing, "Soft (O)")
                                        .on_hover_text("Proportional Editing / Soft Selection (O)\nSmoothly fall off vertex transforms within radius.");
                                    if state.proportional_editing {
                                        ui.add(
                                            egui::DragValue::new(&mut state.proportional_radius)
                                                .speed(0.05)
                                                .range(0.1..=10.0)
                                                .prefix("R "),
                                        )
                                        .on_hover_text("Proportional Editing Falloff Radius");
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
                                    ViewportShadingMode::MatCapCustom => "Custom MatCap",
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
                                    if ui
                                        .selectable_label(
                                            state.viewport_shading == ViewportShadingMode::MatCapCustom,
                                            "MatCap Image...",
                                        )
                                        .on_hover_text("Load a spherical MatCap PNG/JPG image")
                                        .clicked()
                                    {
                                        state.load_custom_matcap_from_dialog();
                                    }
                                    ui.separator();
                                    ui.selectable_value(&mut state.viewport_shading, ViewportShadingMode::Rendered, "Rendered (Live RT)");
                                });

                            draw_viewport_lighting_and_cad_controls(state, ui);
                        });
                    });
            });
        });
    });
}
