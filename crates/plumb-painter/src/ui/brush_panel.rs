//! Left docked brush, channel/mask target, symmetry, and procedural preset panel.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};
use geo_kernel::{PaintBlendMode, PaintChannel};

use crate::brush_alphas::{load_custom_alpha, BrushAlphaStamp};
use crate::gpu_compositor::{compute_kernel_sources, compute_workgroup_size};
use crate::layer_stack::ProceduralFillPreset;
use crate::material_brush::MaterialBrushPreset;
use crate::material_preview::render_material_sphere_thumbnail;
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::shader_fill::{evaluate_shader_fill_with_params, ShaderPatternKind};
use crate::stencil::{load_stencil_image, project_stencil_onto_texture};
use crate::triplanar::apply_triplanar_fill;

pub(super) fn draw_brush_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let prev_channel = state.texture_paint_brush.channel;
    let mut preset_clicked: Option<ProceduralFillPreset> = None;
    let mut shader_fill_clicked: Option<ShaderPatternKind> = None;
    let mut shader_params_changed = false;
    let mut target_changed = false;
    let mut import_alpha_clicked = false;
    let mut import_stencil_clicked = false;
    let mut stamp_stencil_clicked = false;

    egui::SidePanel::left("plumb_painter_brush_panel")
        .default_width(256.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Brush & Channel");
                ui.separator();

                with_session(|session| {
                    crate::brush_presets::draw_brush_presets_and_submesh_ui(ui, state, session);
                    ui.label(egui::RichText::new("Paint Target").strong());
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(!session.editing_mask && !session.editing_skew, "Channel")
                            .clicked()
                            && (session.editing_mask || session.editing_skew)
                        {
                            session.editing_mask = false;
                            session.editing_skew = false;
                            target_changed = true;
                        }
                        if ui
                            .selectable_label(session.editing_mask && !session.editing_skew, "Layer Mask")
                            .clicked()
                            && (!session.editing_mask || session.editing_skew)
                        {
                            if let Some(layer) = session.stack.active_layer_mut() {
                                if layer.mask.is_none() {
                                    layer.enable_mask(255);
                                }
                            }
                            session.editing_mask = true;
                            session.editing_skew = false;
                            target_changed = true;
                        }
                        if ui
                            .selectable_label(session.editing_skew, "Bake Skew")
                            .clicked()
                            && !session.editing_skew
                        {
                            if session.skew_map.is_none() {
                                session.skew_map = Some(geo_kernel::PaintTexture::new(
                                    session.stack.width,
                                    session.stack.height,
                                    [128, 128, 255, 255],
                                ));
                            }
                            session.editing_mask = false;
                            session.editing_skew = true;
                            target_changed = true;
                        }
                    });
                    ui.checkbox(&mut session.multi_channel_brush, "Multi-Channel Brush");
                    ui.checkbox(&mut session.use_world_projection, "World-Space 3D Brush (No Seams)");
                    ui.checkbox(&mut session.gpu_resident_mode, "GPU-Resident Mode (Zero Upload)");
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut session.show_cage_preview, "Show 3D Bake Cage");
                        if ui.small_button("Reset Skew").clicked() {
                            session.skew_map = Some(geo_kernel::PaintTexture::new(
                                session.stack.width,
                                session.stack.height,
                                [128, 128, 255, 255],
                            ));
                        }
                    });
                    ui.checkbox(&mut session.stabilizer.enabled, "Lazy-Mouse Stabilizer");
                    if session.stabilizer.enabled {
                        ui.add(
                            egui::Slider::new(&mut session.stabilizer.leash_radius, 0.01..=0.18)
                                .text("Leash"),
                        );
                        ui.add(
                            egui::Slider::new(&mut session.stabilizer.smoothing, 0.05..=0.92)
                                .text("Smoothing"),
                        );
                    }

                    ui.add_space(4.0);
                    egui::ComboBox::from_label("Alpha Stamp")
                        .selected_text(
                            session
                                .custom_alpha
                                .as_ref()
                                .map_or_else(|| session.active_stamp.label(), |c| c.label.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            for stamp in BrushAlphaStamp::ALL {
                                if ui
                                    .selectable_label(
                                        session.custom_alpha.is_none()
                                            && session.active_stamp == stamp,
                                        stamp.label(),
                                    )
                                    .clicked()
                                {
                                    session.active_stamp = stamp;
                                    session.custom_alpha = None;
                                }
                            }
                        });
                    ui.horizontal(|ui| {
                        if ui.small_button("Import Alpha…").clicked() {
                            import_alpha_clicked = true;
                        }
                        if session.custom_alpha.is_some()
                            && ui.small_button("Clear Alpha").clicked()
                        {
                            session.custom_alpha = None;
                        }
                    });

                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("4-Ch Material Brush").small().strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(session.active_material_brush.is_none(), "Off")
                            .clicked()
                        {
                            session.active_material_brush = None;
                        }
                        for mat in MaterialBrushPreset::ALL {
                            if ui
                                .selectable_label(
                                    session.active_material_brush == Some(mat),
                                    mat.label(),
                                )
                                .clicked()
                            {
                                session.active_material_brush = Some(mat);
                                let (albedo, _, _, _) = mat.channels();
                                state.texture_paint_brush.color = [
                                    albedo[0] as f32 / 255.0,
                                    albedo[1] as f32 / 255.0,
                                    albedo[2] as f32 / 255.0,
                                    1.0,
                                ];
                            }
                        }
                    });
                    if let Some(active_mat) = session.active_material_brush {
                        let (albedo, rough, metal, _) = active_mat.channels();
                        let thumb_id = format!("mat_thumb_{}", active_mat.label());
                        let pixels = render_material_sphere_thumbnail(albedo, rough, metal, 40);
                        let img = egui::ColorImage::from_rgba_unmultiplied([40, 40], &pixels);
                        let tex = ctx.load_texture(thumb_id, img, egui::TextureOptions::LINEAR);
                        ui.horizontal(|ui| {
                            ui.image((tex.id(), egui::vec2(36.0, 36.0)));
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} (R:{:.2} M:{:.2})",
                                    active_mat.label(),
                                    rough as f32 / 255.0,
                                    metal as f32 / 255.0
                                ))
                                .small(),
                            );
                        });
                    }
                    let [wx, wy, _] = compute_workgroup_size();
                    ui.label(
                        egui::RichText::new(format!(
                            "Compute Kernels: {} ({wx}x{wy})",
                            compute_kernel_sources().len()
                        ))
                        .small()
                        .color(tokens.text_muted),
                    );

                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Stencil / Decal").small().strong());
                    ui.horizontal(|ui| {
                        if ui.small_button("Load Decal…").clicked() {
                            import_stencil_clicked = true;
                        }
                        if session.stencil.is_some() && ui.small_button("Stamp Decal").clicked() {
                            stamp_stencil_clicked = true;
                        }
                    });
                    if let Some(ref mut st) = session.stencil {
                        ui.checkbox(&mut session.show_stencil_overlay, "Show Stencil Overlay");
                        ui.add(egui::Slider::new(&mut st.offset_u, 0.0..=1.0).text("Decal U"));
                        ui.add(egui::Slider::new(&mut st.offset_v, 0.0..=1.0).text("Decal V"));
                        ui.add(egui::Slider::new(&mut st.scale, 0.05..=1.5).text("Decal Scale"));
                        ui.add(egui::Slider::new(&mut st.opacity, 0.05..=1.0).text("Decal Opacity"));
                    }

                    ui.horizontal(|ui| {
                        ui.label("Fill Mode:");
                        ui.selectable_value(&mut session.triplanar_fill, false, "UV");
                        ui.selectable_value(&mut session.triplanar_fill, true, "Tri-Planar");
                    });
                    if session.triplanar_fill {
                        ui.add(
                            egui::Slider::new(&mut session.triplanar_scale, 0.5..=6.0)
                                .text("Tri-Planar Scale"),
                        );
                    }
                });

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Target PBR Channel").strong());
                ui.horizontal_wrapped(|ui| {
                    for (ch, lbl) in [
                        (PaintChannel::Albedo, "Albedo"),
                        (PaintChannel::Roughness, "Roughness"),
                        (PaintChannel::Metallic, "Metallic"),
                        (PaintChannel::Height, "Height"),
                    ] {
                        ui.selectable_value(&mut state.texture_paint_brush.channel, ch, lbl);
                    }
                });

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Blend Mode").strong());
                ui.horizontal_wrapped(|ui| {
                    for (mode, lbl) in [
                        (PaintBlendMode::Mix, "Mix"),
                        (PaintBlendMode::Add, "Add"),
                        (PaintBlendMode::Multiply, "Mult"),
                        (PaintBlendMode::Screen, "Screen"),
                        (PaintBlendMode::Erase, "Erase"),
                    ] {
                        ui.selectable_value(&mut state.texture_paint_brush.blend_mode, mode, lbl);
                    }
                });

                ui.add_space(6.0);
                let mut rgb = [
                    state.texture_paint_brush.color[0],
                    state.texture_paint_brush.color[1],
                    state.texture_paint_brush.color[2],
                ];
                ui.horizontal(|ui| {
                    ui.label("Brush Color:");
                    if ui.color_edit_button_rgb(&mut rgb).changed() {
                        state.texture_paint_brush.color[0] = rgb[0];
                        state.texture_paint_brush.color[1] = rgb[1];
                        state.texture_paint_brush.color[2] = rgb[2];
                    }
                });

                // Quick mask / material swatch buttons
                ui.horizontal_wrapped(|ui| {
                    for (lbl, col) in [
                        ("Oak", [0.52, 0.34, 0.20]),
                        ("Iron", [0.30, 0.31, 0.34]),
                        ("Gold", [0.85, 0.67, 0.26]),
                        ("Rust", [0.50, 0.22, 0.11]),
                        ("Moss", [0.28, 0.40, 0.18]),
                        ("White", [1.0, 1.0, 1.0]),
                        ("Black", [0.0, 0.0, 0.0]),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            state.texture_paint_brush.color = [col[0], col[1], col[2], 1.0];
                        }
                    }
                });

                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.radius, 0.02..=2.0)
                        .text("Radius"),
                );
                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.strength, 0.01..=1.0)
                        .text("Strength"),
                );
                ui.add(
                    egui::Slider::new(&mut state.texture_paint_brush.bleed_pixels, 0..=8)
                        .text("Seam Bleed (px)"),
                );

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Symmetry:");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_x, "X");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_y, "Y");
                    ui.toggle_value(&mut state.texture_paint_brush.symmetry_z, "Z");
                });

                ui.separator();
                ui.label(egui::RichText::new("Quick Prop Fills (PlumbWorld)").strong());
                ui.label(
                    egui::RichText::new("Fills the active layer with procedural PBR detail.")
                        .small()
                        .color(tokens.text_muted),
                );
                ui.add_space(4.0);
                for preset in ProceduralFillPreset::ALL {
                    if ui
                        .add_sized(
                            [ui.available_width(), 24.0],
                            egui::Button::new(preset.label()),
                        )
                        .clicked()
                    {
                        preset_clicked = Some(preset);
                    }
                }
                ui.add_space(6.0);
                ui.add_space(6.0);
                super::node_brush_ui::draw_weathering_and_node_materials(ui, state);
                ui.label(egui::RichText::new("Shader-Graph Fills (Emissive)").strong());
                ui.horizontal_wrapped(|ui| {
                    for kind in ShaderPatternKind::ALL {
                        if ui.small_button(kind.label()).clicked() {
                            shader_fill_clicked = Some(kind);
                        }
                    }
                });
                with_session(|session| {
                    if session.active_shader_fill.is_some() {
                        shader_params_changed |= ui
                            .add(egui::Slider::new(&mut session.shader_params.scale, 0.25..=4.0).text("Scale"))
                            .changed();
                        shader_params_changed |= ui
                            .add(egui::Slider::new(&mut session.shader_params.contrast, 0.4..=2.5).text("Contrast"))
                            .changed();
                        shader_params_changed |= ui
                            .add(egui::Slider::new(&mut session.shader_params.emissive_boost, 0.0..=2.5).text("Glow"))
                            .changed();
                    }
                });
            });
        });

    let new_channel = state.texture_paint_brush.channel;
    if import_alpha_clicked {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Alpha Images", &["png", "jpg", "jpeg", "webp", "tga", "bmp", "exr", "hdr"])
            .pick_file()
        {
            match load_custom_alpha(&path) {
                Ok(alpha) => {
                    let lbl = alpha.label.clone();
                    with_session(|s| s.custom_alpha = Some(alpha));
                    state.set_status_message(format!("Loaded custom alpha stamp: {lbl}"));
                }
                Err(err) => state.set_status_message(format!("Alpha load failed: {err}")),
            }
        }
    }
    if import_stencil_clicked {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Decal Images", &["png", "jpg", "jpeg", "webp", "tga", "bmp", "exr", "hdr"])
            .pick_file()
        {
            match load_stencil_image(&path) {
                Ok(decal) => {
                    let lbl = decal.label.clone();
                    with_session(|s| s.stencil = Some(decal));
                    state.set_status_message(format!("Loaded stencil decal: {lbl}"));
                }
                Err(err) => state.set_status_message(format!("Stencil load failed: {err}")),
            }
        }
    }
    if stamp_stencil_clicked {
        let blend = state.texture_paint_brush.blend_mode;
        with_session(|session| {
            let Some(decal) = session.stencil.clone() else {
                return;
            };
            session.history.record(&session.stack);
            let editing_mask = session.editing_mask;
            if let Some(layer) = session.stack.active_layer_mut() {
                let target = if editing_mask {
                    layer.mask.as_mut()
                } else {
                    Some(layer.channel_mut(new_channel))
                };
                if let Some(canvas) = target {
                    project_stencil_onto_texture(canvas, &decal, blend);
                }
            }
            session.stack.mark_dirty();
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message("Stamped stencil decal onto active layer");
    }
    if let Some(kind) = shader_fill_clicked {
        with_session(|session| {
            session.history.record(&session.stack);
            session.active_shader_fill = Some(kind);
            let (albedo, emissive) = evaluate_shader_fill_with_params(
                kind,
                session.stack.width,
                session.stack.height,
                session.shader_params,
            );
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.albedo = albedo;
                session.stack.mark_dirty();
            }
            session.emissive_map = Some(emissive);
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message(format!("Applied Shader-Graph fill: {}", kind.label()));
    } else if shader_params_changed {
        with_session(|session| {
            let Some(kind) = session.active_shader_fill else {
                return;
            };
            let (albedo, emissive) = evaluate_shader_fill_with_params(
                kind,
                session.stack.width,
                session.stack.height,
                session.shader_params,
            );
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.albedo = albedo;
                session.stack.mark_dirty();
            }
            session.emissive_map = Some(emissive);
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
            sync_full_pbr_to_viewport(state, session);
        });
    } else if let Some(preset) = preset_clicked {
        with_session(|session| {
            session.history.record(&session.stack);
            let use_triplanar = session.triplanar_fill;
            let tri_scale = session.triplanar_scale;
            let baked_clone = if use_triplanar {
                session.baked_maps.clone()
            } else {
                None
            };
            if let Some(layer) = session.stack.active_layer_mut() {
                if use_triplanar {
                    apply_triplanar_fill(layer, baked_clone.as_ref(), preset, tri_scale);
                } else {
                    layer.apply_procedural_fill(preset);
                }
                session.stack.mark_dirty();
            }
            sync_active_channel_to_viewport(state, session, new_channel);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message(format!("Filled active layer with {}", preset.label()));
    } else if target_changed || new_channel != prev_channel {
        with_session(|session| {
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, new_channel);
        });
    }
}
