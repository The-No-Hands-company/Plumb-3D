//! Inspector panel for Grease Pencil object editing and layer management.

use graph_engine::{GpBlendMode, GpLayer, GpObject};

use crate::state::AppState;

pub fn draw_grease_pencil_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Grease Pencil");
    ui.separator();

    ui.horizontal(|ui| {
        if ui.button("+ New GP Object").clicked() {
            let obj = GpObject::new(format!("GP Object {}", state.gp_registry.objects.len() + 1));
            state.gp_registry.add(obj);
        }
        let draw_resp = ui
            .selectable_label(state.gp_draw_mode, "✏ Draw Mode")
            .on_hover_text("Click & drag in the viewport to sketch freehand Grease Pencil strokes");
        if draw_resp.clicked() {
            state.gp_draw_mode = !state.gp_draw_mode;
            if state.gp_draw_mode && state.gp_registry.objects.is_empty() {
                state.gp_registry.add(GpObject::new("GP Sketch"));
            }
            state.set_status_message(if state.gp_draw_mode {
                "Grease Pencil Draw Mode: ON (drag in viewport to sketch)"
            } else {
                "Grease Pencil Draw Mode: OFF"
            });
        }
    });

    if state.gp_registry.objects.is_empty() {
        ui.label(egui::RichText::new("No Grease Pencil objects.").italics());
        return;
    }

    // Object selector
    let names: Vec<String> = state.gp_registry.objects.iter().map(|o| o.name.clone()).collect();
    let mut active = state.gp_registry.active.unwrap_or(0);
    egui::ComboBox::from_id_salt("gp_object_selector")
        .selected_text(&names[active])
        .show_ui(ui, |ui| {
            for (i, name) in names.iter().enumerate() {
                if ui.selectable_label(active == i, name).clicked() {
                    active = i;
                }
            }
        });
    state.gp_registry.active = Some(active);

    let Some(obj) = state.gp_registry.objects.get_mut(active) else { return };

    ui.separator();
    ui.checkbox(&mut obj.use_world_space, "World Space Strokes")
        .on_hover_text("Draw strokes anchored to 3D world space (vs. screen overlay)");
    ui.add(egui::DragValue::new(&mut obj.fps).speed(0.5).range(1.0..=120.0).prefix("FPS "));

    ui.separator();
    ui.label(egui::RichText::new("Layers").strong());

    let mut to_remove: Option<usize> = None;
    let active_layer = obj.active_layer;
    for (i, layer) in obj.layers.iter_mut().enumerate() {
        let selected = i == active_layer;
        ui.horizontal(|ui| {
            if ui.selectable_label(selected, &layer.name).clicked() {
                obj.active_layer = i;
            }
            ui.checkbox(&mut layer.hide, "").on_hover_text("Hide layer");
            ui.checkbox(&mut layer.locked, "🔒").on_hover_text("Lock layer");
            if ui.small_button("✕").clicked() {
                to_remove = Some(i);
            }
        });
        if selected {
            draw_layer_settings(ui, layer);
        }
    }
    if let Some(idx) = to_remove {
        if obj.layers.len() > 1 {
            obj.layers.remove(idx);
            obj.active_layer = obj.active_layer.min(obj.layers.len() - 1);
        }
    }

    if ui.small_button("+ Layer").clicked() {
        let n = obj.layers.len() + 1;
        obj.add_layer(format!("Layer {n}"));
    }

    ui.separator();
    ui.label(egui::RichText::new("Active Layer Keyframes").strong());
    if let Some(layer) = obj.layers.get(obj.active_layer) {
        let frame_numbers: Vec<i32> = layer.frames.iter().map(|f| f.frame_number).collect();
        let frame_count = frame_numbers.len();
        ui.label(format!("{frame_count} keyframe(s)"));
        for &fn_num in &frame_numbers {
            ui.label(format!("  Frame {fn_num}"));
        }
    }
    if ui.small_button("+ Keyframe (current)").clicked() {
        let frame = state.animation.current_frame.round() as i32;
        if let Some(layer) = obj.layers.get_mut(obj.active_layer) {
            layer.add_keyframe(frame);
            state.set_status_message(format!("Added GP keyframe at frame {frame}"));
        }
    }
}

fn draw_layer_settings(ui: &mut egui::Ui, layer: &mut GpLayer) {
    ui.indent("gp_layer_settings", |ui| {
        ui.add(egui::Slider::new(&mut layer.opacity, 0.0..=1.0).text("Opacity"));
        egui::ComboBox::from_label("Blend Mode")
            .selected_text(blend_label(layer.blend_mode))
            .show_ui(ui, |ui| {
                for mode in [
                    GpBlendMode::Normal, GpBlendMode::Multiply, GpBlendMode::Add,
                    GpBlendMode::Subtract, GpBlendMode::Overlay,
                ] {
                    if ui.selectable_label(layer.blend_mode == mode, blend_label(mode)).clicked() {
                        layer.blend_mode = mode;
                    }
                }
            });
        ui.checkbox(&mut layer.onion_enabled, "Onion Skin");
        if layer.onion_enabled {
            ui.add(egui::Slider::new(&mut layer.onion_frames_before, 0..=5).text("Before frames"));
            ui.add(egui::Slider::new(&mut layer.onion_frames_after, 0..=5).text("After frames"));
        }
    });
}

fn blend_label(mode: GpBlendMode) -> &'static str {
    match mode {
        GpBlendMode::Normal => "Normal",
        GpBlendMode::Multiply => "Multiply",
        GpBlendMode::Add => "Add",
        GpBlendMode::Subtract => "Subtract",
        GpBlendMode::Overlay => "Overlay",
    }
}
