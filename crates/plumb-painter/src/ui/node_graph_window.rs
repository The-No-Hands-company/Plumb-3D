//! Interactive visual Node-Wire Editor for `graph-engine` [`ShaderNodeGraph`].

use app::state::AppState;
use graph_engine::material_presets::BuiltInPreset;
use graph_engine::shader_nodes::{MixBlendType, ShaderNodeKind, VoronoiFeature};

use crate::node_material::evaluate_node_graph_preset;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};

pub(super) fn draw_node_graph_window(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let mut open = with_session(|s| s.show_node_graph_editor);
    if !open {
        return;
    }

    let mut apply_preset = false;
    let mut apply_custom = false;
    egui::Window::new("ShaderNodeGraph Visual Editor")
        .open(&mut open)
        .default_size([460.0, 340.0])
        .show(&ctx, |ui| {
            with_session(|session| {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("+ Noise").clicked() {
                        session.custom_shader_graph.add_node(ShaderNodeKind::NoiseTexture {
                            scale: 6.0,
                            detail: 3.0,
                            roughness: 0.5,
                            distortion: 0.2,
                        });
                        session.node_positions.push([40.0, 170.0]);
                    }
                    if ui.small_button("+ Voronoi").clicked() {
                        session.custom_shader_graph.add_node(ShaderNodeKind::VoronoiTexture {
                            scale: 8.0,
                            feature: VoronoiFeature::F1,
                        });
                        session.node_positions.push([150.0, 170.0]);
                    }
                    if ui.small_button("+ Mix RGB").clicked() {
                        session.custom_shader_graph.add_node(ShaderNodeKind::MixRgb {
                            blend_type: MixBlendType::Mix,
                            factor: 0.5,
                        });
                        session.node_positions.push([260.0, 170.0]);
                    }
                    if ui.small_button("+ ColorRamp").clicked() {
                        session.custom_shader_graph.add_node(ShaderNodeKind::ColorRamp {
                            stops: vec![
                                (0.15, [0.12, 0.14, 0.22, 1.0]),
                                (0.85, [0.88, 0.56, 0.24, 1.0]),
                            ],
                        });
                        session.node_positions.push([140.0, 220.0]);
                    }
                    if ui.small_button("+ Bump").clicked() {
                        session.custom_shader_graph.add_node(ShaderNodeKind::Bump {
                            strength: 1.0,
                            distance: 0.1,
                        });
                        session.node_positions.push([250.0, 220.0]);
                    }
                    if ui.small_button("+ AO").clicked() {
                        session
                            .custom_shader_graph
                            .add_node(ShaderNodeKind::AmbientOcclusion {
                                samples: 16,
                                distance: 1.0,
                            });
                        session.node_positions.push([40.0, 220.0]);
                    }
                    if ui.small_button("Reset Graph").clicked() {
                        session.custom_shader_graph =
                            graph_engine::ShaderNodeGraph::new_principled("Custom PBR");
                        session.node_positions = vec![[40.0, 60.0], [260.0, 60.0]];
                        session.pending_wire_from = None;
                    }
                });

                // Interactive node-wire canvas
                let (canvas_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 165.0),
                    egui::Sense::hover(),
                );
                let painter = ui.painter_at(canvas_rect);
                painter.rect_filled(canvas_rect, 4.0, egui::Color32::from_rgb(22, 24, 29));

                while session.node_positions.len() < session.custom_shader_graph.nodes.len() {
                    let i = session.node_positions.len();
                    session.node_positions.push([24.0 + (i as f32) * 90.0, 40.0]);
                }

                for link in &session.custom_shader_graph.links {
                    if let (Some(fp), Some(tp)) = (
                        session.node_positions.get(link.from_node),
                        session.node_positions.get(link.to_node),
                    ) {
                        let p0 = canvas_rect.min + egui::vec2(fp[0] + 104.0, fp[1] + 22.0);
                        let p3 = canvas_rect.min + egui::vec2(tp[0], tp[1] + 22.0);
                        let p1 = p0 + egui::vec2(36.0, 0.0);
                        let p2 = p3 - egui::vec2(36.0, 0.0);
                        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                            [p0, p1, p2, p3],
                            false,
                            egui::Color32::TRANSPARENT,
                            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 185, 85)),
                        ));
                    }
                }

                for idx in 0..session.custom_shader_graph.nodes.len() {
                    let pos = session.node_positions[idx];
                    let card_rect = egui::Rect::from_min_size(
                        canvas_rect.min + egui::vec2(pos[0], pos[1]),
                        egui::vec2(104.0, 44.0),
                    );
                    let resp = ui.interact(
                        card_rect,
                        egui::Id::new(("shader_node_card", idx)),
                        egui::Sense::click_and_drag(),
                    );
                    if resp.dragged() {
                        let d = resp.drag_delta();
                        session.node_positions[idx][0] =
                            (session.node_positions[idx][0] + d.x).clamp(4.0, canvas_rect.width() - 108.0);
                        session.node_positions[idx][1] =
                            (session.node_positions[idx][1] + d.y).clamp(4.0, canvas_rect.height() - 48.0);
                    }
                    if resp.clicked() {
                        if let Some(from) = session.pending_wire_from.take() {
                            if from != idx {
                                session.custom_shader_graph.link(from, 0, idx, 0);
                            }
                        } else {
                            session.pending_wire_from = Some(idx);
                        }
                    }
                    let border = if session.pending_wire_from == Some(idx) {
                        egui::Color32::from_rgb(255, 195, 75)
                    } else {
                        egui::Color32::from_rgb(80, 90, 108)
                    };
                    painter.rect_filled(card_rect, 4.0, egui::Color32::from_rgb(38, 42, 50));
                    painter.rect_stroke(card_rect, 4.0, egui::Stroke::new(1.5_f32, border));
                    let title = node_label(&session.custom_shader_graph.nodes[idx]);
                    painter.text(
                        card_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{idx}: {title}"),
                        egui::FontId::proportional(10.5),
                        egui::Color32::from_rgb(225, 230, 238),
                    );
                }

                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    for (preset, lbl) in [
                        (BuiltInPreset::Chrome, "Chrome"),
                        (BuiltInPreset::Gold, "Gold"),
                        (BuiltInPreset::RoughPlastic, "Plastic"),
                        (BuiltInPreset::MatteClay, "Clay"),
                        (BuiltInPreset::EmissionLight, "Emission"),
                    ] {
                        if ui
                            .selectable_label(session.active_node_preset == preset, lbl)
                            .clicked()
                        {
                            session.active_node_preset = preset;
                            apply_preset = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("Evaluate Custom Graph → Layer").clicked() {
                        apply_custom = true;
                    }
                    if ui.small_button("Save → .pmat Lib").clicked() {
                        let lib_dir = crate::user_library::default_library_root().join("smart_mats");
                        let _ = std::fs::create_dir_all(&lib_dir);
                        let manifest = crate::smart_material::capture_smart_material(
                            format!("Graph_{}", session.custom_shader_graph.nodes.len()),
                            &session.stack,
                        );
                        let p = lib_dir.join(format!("{}.pmat", manifest.name.to_lowercase()));
                        if crate::smart_material::save_smart_material(&manifest, &p).is_ok() {
                            session.extra_shelf.refresh_user_library();
                        }
                    }
                    ui.label(
                        egui::RichText::new("(Click node A then node B to wire)")
                            .small()
                            .weak(),
                    );
                });
                ui.separator();
                draw_selected_node_params(ui, session);
            });
        });

    with_session(|s| s.show_node_graph_editor = open);
    if apply_custom || apply_preset {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            session.history.record(&session.stack);
            let w = session.stack.width;
            let h = session.stack.height;
            if apply_custom {
                let (albedo, roughness, metallic, height) =
                    crate::node_material::evaluate_custom_graph_per_pixel(
                        &session.custom_shader_graph,
                        w,
                        h,
                        session.baked_maps.as_ref(),
                    );
                if let Some(layer) = session.stack.active_layer_mut() {
                    layer.albedo = albedo;
                    layer.roughness = roughness;
                    layer.metallic = metallic;
                    layer.height = height;
                    session.stack.mark_dirty();
                }
            } else {
                let (albedo, rough, metal, emi) =
                    evaluate_node_graph_preset(session.active_node_preset, w, h, session.shader_params.scale);
                if let Some(layer) = session.stack.active_layer_mut() {
                    layer.albedo = albedo;
                    layer.roughness = rough;
                    layer.metallic = metal;
                    session.stack.mark_dirty();
                }
                session.emissive_map = emi;
            }
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message("Evaluated ShaderNodeGraph into active layer");
    }
}

fn draw_selected_node_params(
    ui: &mut egui::Ui,
    session: &mut crate::painter_state::PainterSession,
) {
    let idx = session
        .pending_wire_from
        .unwrap_or_else(|| session.custom_shader_graph.nodes.len().saturating_sub(1));
    let Some(node) = session.custom_shader_graph.nodes.get_mut(idx) else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(format!("Node #{idx}:")).strong());
        match node {
            ShaderNodeKind::NoiseTexture {
                scale,
                detail,
                distortion,
                ..
            } => {
                ui.add(egui::DragValue::new(scale).speed(0.1).range(0.5..=32.0).prefix("Scale "));
                ui.add(egui::DragValue::new(detail).speed(0.1).range(1.0..=6.0).prefix("Detail "));
                ui.add(egui::DragValue::new(distortion).speed(0.05).range(0.0..=3.0).prefix("Dist "));
            }
            ShaderNodeKind::VoronoiTexture { scale, .. } => {
                ui.add(egui::DragValue::new(scale).speed(0.1).range(0.5..=32.0).prefix("Scale "));
            }
            ShaderNodeKind::MixRgb { factor, .. } => {
                ui.add(egui::Slider::new(factor, 0.0..=1.0).text("Mix"));
            }
            ShaderNodeKind::Bump { strength, .. } => {
                ui.add(egui::Slider::new(strength, 0.0..=2.0).text("Strength"));
            }
            ShaderNodeKind::AmbientOcclusion { distance, .. } => {
                ui.add(egui::Slider::new(distance, 0.1..=2.0).text("AO Dist"));
            }
            ShaderNodeKind::PrincipledBsdf {
                metallic,
                roughness,
                ..
            } => {
                ui.add(egui::Slider::new(metallic, 0.0..=1.0).text("Metal"));
                ui.add(egui::Slider::new(roughness, 0.04..=1.0).text("Rough"));
            }
            ShaderNodeKind::ColorRamp { stops } => {
                if let Some((pos, _)) = stops.first_mut() {
                    ui.add(egui::Slider::new(pos, 0.0..=0.9).text("Stop 0"));
                }
                if let Some((pos, _)) = stops.get_mut(1) {
                    ui.add(egui::Slider::new(pos, 0.1..=1.0).text("Stop 1"));
                }
            }
            _ => {
                ui.label("No editable parameters");
            }
        }
    });
}

fn node_label(kind: &ShaderNodeKind) -> &'static str {
    match kind {
        ShaderNodeKind::PrincipledBsdf { .. } => "Principled",
        ShaderNodeKind::MaterialOutput => "Output",
        ShaderNodeKind::NoiseTexture { .. } => "Noise",
        ShaderNodeKind::VoronoiTexture { .. } => "Voronoi",
        ShaderNodeKind::MixRgb { .. } => "Mix RGB",
        ShaderNodeKind::ColorRamp { .. } => "ColorRamp",
        ShaderNodeKind::Bump { .. } => "Bump",
        ShaderNodeKind::AmbientOcclusion { .. } => "AO",
        _ => "Node",
    }
}
