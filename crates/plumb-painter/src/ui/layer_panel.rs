//! Right docked UDIM switcher, layer stack, masks, filters, and PBR export panel.

use app::state::AppState;
use app::ui::theme::{ThemePreset, ThemeTokens};

use crate::adjustments::{apply_adjustment_filter, AdjustmentParams, LayerAdjustmentFilter};
use crate::filter_stack::{LayerFilterKind, LayerFilterNode};
use crate::layer_stack::PainterBlendMode;
use crate::painter_state::{
    bake_active_mesh_maps, bake_high_to_low_from_file, sync_active_channel_to_viewport,
    sync_full_pbr_to_viewport, with_session,
};
use crate::smart_masks::{generate_smart_mask, SmartMaskGenerator};
use crate::ui::export_panel::draw_export_controls;

pub(super) fn draw_layer_and_export_panel(state: &mut AppState) {
    let tokens = ThemeTokens::from_preset(ThemePreset::default());
    let ctx = state.egui_ctx.clone();
    let active_channel = state.texture_paint_brush.channel;
    let mut needs_sync = false;
    let mut pending_bake = false;
    let mut pending_bake_h2l = false;
    let mut pending_smart_mask: Option<SmartMaskGenerator> = None;
    let mut pending_filter: Option<LayerAdjustmentFilter> = None;

    egui::SidePanel::right("plumb_painter_layer_panel")
        .default_width(288.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(10.0)),
        )
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Layers, Masks & Export");
                ui.separator();

                with_session(|session| {
                    if let Some(tex) = &session.preview_texture {
                        let mode_lbl = if session.editing_mask {
                            "Mask".to_string()
                        } else {
                            format!("{active_channel:?}")
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "UV Preview ({mode_lbl} — {}x{})",
                                session.stack.width, session.stack.height
                            ))
                            .small()
                            .color(tokens.text_muted),
                        );
                        let size = ui.available_width().min(180.0);
                        ui.image((tex.id(), egui::vec2(size, size)));
                        ui.separator();
                    }

                    // Mari-style UDIM multi-tile switcher (1001, 1002, ...)
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("UDIM:").small().strong());
                        let tile_ids = session.udim_tiles.tile_ids();
                        for tid in tile_ids {
                            let selected = tid == session.udim_tiles.active_tile;
                            if ui.selectable_label(selected, tid.raw().to_string()).clicked()
                                && !selected
                            {
                                let prev = session.udim_tiles.active_tile;
                                session.udim_tiles.tiles.insert(prev, session.stack.clone());
                                if let Some(next_stack) =
                                    session.udim_tiles.tiles.get(&tid).cloned()
                                {
                                    session.stack = next_stack;
                                    session.udim_tiles.active_tile = tid;
                                    session.preview_revision = 0;
                                    needs_sync = true;
                                }
                            }
                        }
                        if ui.small_button("+ Tile").clicked() {
                            let prev = session.udim_tiles.active_tile;
                            session.udim_tiles.tiles.insert(prev, session.stack.clone());
                            if let Some(new_id) = session.udim_tiles.add_next_tile() {
                                if let Some(new_stack) =
                                    session.udim_tiles.tiles.get(&new_id).cloned()
                                {
                                    session.stack = new_stack;
                                    session.preview_revision = 0;
                                    needs_sync = true;
                                }
                            }
                        }
                        if session.udim_tiles.tiles.len() > 1
                            && ui.small_button("Del Tile").clicked()
                            && session.udim_tiles.remove_active_tile()
                        {
                            let next_id = session.udim_tiles.active_tile;
                            if let Some(next_stack) =
                                session.udim_tiles.tiles.get(&next_id).cloned()
                            {
                                session.stack = next_stack;
                                session.preview_revision = 0;
                                needs_sync = true;
                            }
                        }
                    });
                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("+ Layer").clicked() {
                            session.history.record(&session.stack);
                            let idx = session.stack.layers.len() + 1;
                            session.stack.add_layer(format!("Layer {idx}"));
                            needs_sync = true;
                        }
                        if ui.button("Dup").clicked() {
                            session.history.record(&session.stack);
                            session.stack.duplicate_active_layer();
                            needs_sync = true;
                        }
                        if ui.button("Up").clicked() && session.stack.move_active_up() {
                            needs_sync = true;
                        }
                        if ui.button("Down").clicked() && session.stack.move_active_down() {
                            needs_sync = true;
                        }
                        if ui.button("Del").clicked() {
                            session.history.record(&session.stack);
                            if session.stack.remove_active_layer() {
                                needs_sync = true;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    let active_idx = session.stack.active_index;
                    let layer_count = session.stack.layers.len();
                    for rev_i in (0..layer_count).rev() {
                        let is_selected = rev_i == active_idx;
                        let layer = &mut session.stack.layers[rev_i];
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut layer.visible, "").changed() {
                                needs_sync = true;
                            }
                            let mask_tag = if layer.mask.is_some() { " [M]" } else { "" };
                            if ui
                                .selectable_label(is_selected, format!("{}{mask_tag}", layer.name))
                                .clicked()
                            {
                                session.stack.active_index = rev_i;
                                session.preview_revision = 0;
                            }
                        });
                    }

                    if let Some(active) = session.stack.active_layer_mut() {
                        ui.separator();
                        ui.label(egui::RichText::new(format!("Active: {}", active.name)).strong());
                        ui.text_edit_singleline(&mut active.name);

                        let mut blend_changed = false;
                        egui::ComboBox::from_label("Blend")
                            .selected_text(active.blend_mode.label())
                            .show_ui(ui, |ui| {
                                for mode in PainterBlendMode::ALL {
                                    if ui
                                        .selectable_value(
                                            &mut active.blend_mode,
                                            mode,
                                            mode.label(),
                                        )
                                        .changed()
                                    {
                                        blend_changed = true;
                                    }
                                }
                            });
                        if blend_changed {
                            needs_sync = true;
                        }

                        if ui
                            .add(egui::Slider::new(&mut active.opacity, 0.0..=1.0).text("Opacity"))
                            .changed()
                        {
                            needs_sync = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label("Anchor:");
                            ui.add(
                                egui::TextEdit::singleline(&mut active.anchor_name)
                                    .hint_text("e.g. scratches")
                                    .desired_width(120.0),
                            );
                        });

                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Layer Mask").strong());
                        ui.horizontal_wrapped(|ui| {
                            if active.mask.is_none() {
                                if ui.small_button("+ Reveal All").clicked() {
                                    active.enable_mask(255);
                                    needs_sync = true;
                                }
                                if ui.small_button("+ Hide All").clicked() {
                                    active.enable_mask(0);
                                    needs_sync = true;
                                }
                            } else {
                                if ui.checkbox(&mut active.mask_enabled, "Enabled").changed() {
                                    needs_sync = true;
                                }
                                if ui.small_button("Invert").clicked() {
                                    active.invert_mask();
                                    needs_sync = true;
                                }
                                if ui.small_button("Remove").clicked() {
                                    active.remove_mask();
                                    session.editing_mask = false;
                                    needs_sync = true;
                                }
                            }
                        });
                    }

                    let anchors = session.stack.anchor_names();
                    if !anchors.is_empty() {
                        let mut selected_anchor: Option<String> = None;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new("Link Mask:").small());
                            for name in &anchors {
                                if ui.small_button(format!("@{name}")).clicked() {
                                    selected_anchor = Some(name.clone());
                                }
                            }
                        });
                        if let Some(name) = selected_anchor {
                            session.history.record(&session.stack);
                            if session.stack.copy_anchor_to_active_mask(&name) {
                                needs_sync = true;
                            }
                        }
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Smart Masks (Baked Geometry)").strong());
                    if ui.button("Bake Mesh Maps (AO/Curv/Nrm/Pos/Thk)").clicked() {
                        pending_bake = true;
                    }
                    ui.add(
                        egui::Slider::new(&mut session.cage_distance, 0.02..=2.0)
                            .text("Cage Dist"),
                    );
                    if ui.button("Bake High → Low Normal…").clicked() {
                        pending_bake_h2l = true;
                    }
                    ui.add(
                        egui::Slider::new(&mut session.mask_strength, 0.1..=2.0)
                            .text("Mask Strength"),
                    );
                    ui.add(
                        egui::Slider::new(&mut session.mask_contrast, 0.3..=4.0)
                            .text("Mask Contrast"),
                    );
                    for gen in SmartMaskGenerator::ALL {
                        if ui
                            .add_sized([ui.available_width(), 22.0], egui::Button::new(gen.label()))
                            .clicked()
                        {
                            pending_smart_mask = Some(gen);
                        }
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 22.0],
                            egui::Button::new("Compose Mask Stack (Edge + Paint)"),
                        )
                        .clicked()
                    {
                        let anchors = session.stack.anchor_names();
                        let mut anchor_map = std::collections::HashMap::new();
                        for name in anchors {
                            if let Some(src) = session.stack.layers.iter().find(|l| l.anchor_name == name) {
                                anchor_map.insert(name, src.albedo.clone());
                            }
                        }
                        let w = session.stack.width;
                        let h = session.stack.height;
                        let strength = session.mask_strength;
                        let contrast = session.mask_contrast;
                        let baked = session.baked_maps.clone();
                        let existing_paint = session
                            .stack
                            .active_layer_mut()
                            .and_then(|l| l.mask.clone());
                        let mut nodes = vec![
                            crate::mask_stack::MaskStackNode::Fill(255),
                            crate::mask_stack::MaskStackNode::Generator {
                                preset: SmartMaskGenerator::ALL[0],
                                strength,
                                contrast,
                            },
                        ];
                        if let Some(paint) = existing_paint {
                            nodes.push(crate::mask_stack::MaskStackNode::Paint(paint));
                        }
                        if let Some(first_anchor) = anchor_map.keys().next().cloned() {
                            nodes.push(crate::mask_stack::MaskStackNode::Anchor(first_anchor));
                        }
                        nodes.push(crate::mask_stack::MaskStackNode::Filter(LayerFilterNode {
                            enabled: true,
                            kind: LayerFilterKind::default_levels(),
                        }));
                        let stack = crate::mask_stack::MaskStack { nodes };
                        let evaluated = stack.evaluate(w, h, baked.as_ref(), &anchor_map);
                        if let Some(active) = session.stack.active_layer_mut() {
                            active.mask = Some(evaluated);
                            active.mask_enabled = true;
                            needs_sync = true;
                        }
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Non-Destructive Filter Stack").strong());
                    if let Some(active) = session.stack.active_layer_mut() {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("+ Invert").clicked() {
                                active.filters.push(LayerFilterNode {
                                    enabled: true,
                                    kind: LayerFilterKind::Invert,
                                });
                                needs_sync = true;
                            }
                            if ui.small_button("+ Levels").clicked() {
                                active.filters.push(LayerFilterNode {
                                    enabled: true,
                                    kind: LayerFilterKind::default_levels(),
                                });
                                needs_sync = true;
                            }
                            if ui.small_button("+ HSL").clicked() {
                                active.filters.push(LayerFilterNode {
                                    enabled: true,
                                    kind: LayerFilterKind::default_hsl(),
                                });
                                needs_sync = true;
                            }
                            if ui.small_button("+ Blur").clicked() {
                                active.filters.push(LayerFilterNode {
                                    enabled: true,
                                    kind: LayerFilterKind::SoftBlur,
                                });
                                needs_sync = true;
                            }
                            if ui.small_button("+ Sharpen").clicked() {
                                active.filters.push(LayerFilterNode {
                                    enabled: true,
                                    kind: LayerFilterKind::default_sharpen(),
                                });
                                needs_sync = true;
                            }
                        });
                        let mut remove_idx: Option<usize> = None;
                        for (idx, node) in active.filters.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut node.enabled, node.kind.label()).changed() {
                                    needs_sync = true;
                                }
                                if ui.small_button("X").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                            match &mut node.kind {
                                LayerFilterKind::Levels { black, white, gamma } => {
                                    needs_sync |= ui.add(egui::Slider::new(black, 0.0..=0.8).text("Blk")).changed();
                                    needs_sync |= ui.add(egui::Slider::new(white, 0.2..=1.0).text("Wht")).changed();
                                    needs_sync |= ui.add(egui::Slider::new(gamma, 0.3..=3.0).text("Gam")).changed();
                                }
                                LayerFilterKind::Hsl { sat_scale, light_offset } => {
                                    needs_sync |= ui.add(egui::Slider::new(sat_scale, 0.0..=2.0).text("Sat")).changed();
                                    needs_sync |= ui.add(egui::Slider::new(light_offset, -0.4..=0.4).text("Lgt")).changed();
                                }
                                LayerFilterKind::Sharpen { amount } => {
                                    needs_sync |= ui.add(egui::Slider::new(amount, 0.0..=2.0).text("Amt")).changed();
                                }
                                _ => {}
                            }
                        }
                        if let Some(idx) = remove_idx {
                            active.filters.remove(idx);
                            needs_sync = true;
                        }
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Apply Destructive Filter").small().strong());
                    ui.horizontal_wrapped(|ui| {
                        for filter in LayerAdjustmentFilter::ALL {
                            if ui.small_button(filter.label()).clicked() {
                                pending_filter = Some(filter);
                            }
                        }
                    });

                    if needs_sync {
                        session.stack.mark_dirty();
                    }

                    ui.separator();
                    ui.add(
                        egui::Slider::new(&mut session.normal_strength, 0.25..=8.0)
                            .text("Normal Depth"),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Export Name:");
                        ui.text_edit_singleline(&mut session.export_stem);
                    });
                });

                if let Some(filter) = pending_filter {
                    with_session(|session| {
                        session.history.record(&session.stack);
                        let editing_mask = session.editing_mask;
                        if let Some(layer) = session.stack.active_layer_mut() {
                            let target = if editing_mask {
                                layer.mask.as_mut()
                            } else {
                                Some(layer.channel_mut(active_channel))
                            };
                            if let Some(canvas) = target {
                                apply_adjustment_filter(
                                    canvas,
                                    filter,
                                    AdjustmentParams::default(),
                                );
                            }
                        }
                        session.stack.mark_dirty();
                        session.preview_revision = 0;
                        sync_active_channel_to_viewport(state, session, active_channel);
                        sync_full_pbr_to_viewport(state, session);
                    });
                    state.set_status_message(format!("Applied filter: {}", filter.label()));
                }
                if pending_bake {
                    bake_active_mesh_maps(state);
                }
                if pending_bake_h2l {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("High-Poly Mesh", &["obj", "glb", "stl"])
                        .pick_file()
                    {
                        bake_high_to_low_from_file(state, &path);
                    }
                }
                if let Some(gen) = pending_smart_mask {
                    let applied = with_session(|session| {
                        let Some(ref baked) = session.baked_maps else {
                            return false;
                        };
                        session.history.record(&session.stack);
                        let mask = generate_smart_mask(
                            baked,
                            gen,
                            session.stack.width,
                            session.stack.height,
                            session.mask_strength,
                            session.mask_contrast,
                        );
                        if let Some(layer) = session.stack.active_layer_mut() {
                            layer.mask = Some(mask);
                            layer.mask_enabled = true;
                        }
                        session.stack.mark_dirty();
                        sync_active_channel_to_viewport(state, session, active_channel);
                        sync_full_pbr_to_viewport(state, session);
                        true
                    });
                    if applied {
                        state.set_status_message(format!("Applied smart mask: {}", gen.label()));
                    } else {
                        state.set_status_message("Bake Mesh Maps first to apply smart masks");
                    }
                } else if needs_sync {
                    with_session(|session| {
                        sync_active_channel_to_viewport(state, session, active_channel);
                        sync_full_pbr_to_viewport(state, session);
                    });
                }

                ui.add_space(6.0);
                draw_export_controls(ui, state);
            });
        });
}
