//! Interactive per-layer Mask Stack Editor (`Fill`, `Generator`, `Filter`, `Anchor`).

use app::state::AppState;

use crate::filter_stack::{LayerFilterKind, LayerFilterNode};
use crate::mask_stack::{MaskStack, MaskStackNode};
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};
use crate::smart_masks::SmartMaskGenerator;

pub(super) fn draw_mask_stack_window(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let mut open = with_session(|s| s.show_mask_editor);
    if !open {
        return;
    }

    let mut apply_clicked = false;
    egui::Window::new("Mask Stack Editor")
        .open(&mut open)
        .default_size([290.0, 280.0])
        .show(&ctx, |ui| {
            with_session(|session| {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("+ Fill").clicked() {
                        session.editable_mask_stack.nodes.push(MaskStackNode::Fill(220));
                    }
                    if ui.small_button("+ Edge Wear").clicked() {
                        session.editable_mask_stack.nodes.push(MaskStackNode::Generator {
                            preset: SmartMaskGenerator::ALL[0],
                            strength: session.mask_strength,
                            contrast: session.mask_contrast,
                        });
                    }
                    if ui.small_button("+ Crevice").clicked() {
                        session.editable_mask_stack.nodes.push(MaskStackNode::Generator {
                            preset: SmartMaskGenerator::ALL[1],
                            strength: session.mask_strength,
                            contrast: session.mask_contrast,
                        });
                    }
                    if ui.small_button("+ Invert").clicked() {
                        session
                            .editable_mask_stack
                            .nodes
                            .push(MaskStackNode::Filter(LayerFilterNode {
                                enabled: true,
                                kind: LayerFilterKind::Invert,
                            }));
                    }
                    if ui.small_button("+ Levels").clicked() {
                        session
                            .editable_mask_stack
                            .nodes
                            .push(MaskStackNode::Filter(LayerFilterNode {
                                enabled: true,
                                kind: LayerFilterKind::default_levels(),
                            }));
                    }
                });
                ui.separator();

                let mut remove_idx: Option<usize> = None;
                for (i, node) in session.editable_mask_stack.nodes.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let lbl = match node {
                            MaskStackNode::Fill(v) => {
                                ui.add(egui::DragValue::new(v).range(0..=255));
                                "Fill"
                            }
                            MaskStackNode::Generator { preset, .. } => preset.label(),
                            MaskStackNode::Paint(_) => "Paint",
                            MaskStackNode::Anchor(a) => a.as_str(),
                            MaskStackNode::Filter(f) => f.kind.label(),
                        };
                        ui.label(format!("{}. {lbl}", i + 1));
                        if ui.small_button("×").clicked() {
                            remove_idx = Some(i);
                        }
                    });
                }
                if let Some(i) = remove_idx {
                    session.editable_mask_stack.nodes.remove(i);
                }

                ui.add_space(6.0);
                if ui.button("Evaluate Mask Stack → Active Layer").clicked() {
                    apply_clicked = true;
                }
            });
        });

    with_session(|s| s.show_mask_editor = open);
    if apply_clicked {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            let anchors = session.stack.anchor_names();
            let mut anchor_map = std::collections::HashMap::new();
            for name in anchors {
                if let Some(src) = session.stack.layers.iter().find(|l| l.anchor_name == name) {
                    anchor_map.insert(name, src.albedo.clone());
                }
            }
            let evaluated = session.editable_mask_stack.evaluate(
                session.stack.width,
                session.stack.height,
                session.baked_maps.as_ref(),
                &anchor_map,
            );
            if let Some(layer) = session.stack.active_layer_mut() {
                layer.mask = Some(evaluated);
                layer.mask_enabled = true;
                session.stack.mark_dirty();
            }
            session.preview_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
        });
        state.set_status_message("Evaluated non-destructive Mask Stack onto active layer");
    }
    let _ = MaskStack::default();
}
