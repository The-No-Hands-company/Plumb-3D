use crate::state::AppState;
use egui::Ui;
use graph_engine::{LengthUnit, OutputFormat, UnitSystem};

pub fn draw_scene_properties_section(state: &mut AppState, ui: &mut Ui) {
    egui::CollapsingHeader::new("Scene Properties")
        .default_open(false)
        .show(ui, |ui| {
            let sp = &mut state.scene_properties;

            ui.label(egui::RichText::new("Frame Range").strong());
            ui.horizontal(|ui| {
                ui.label("Start:");
                ui.add(egui::DragValue::new(&mut sp.frame_start).speed(1));
                ui.label("End:");
                ui.add(egui::DragValue::new(&mut sp.frame_end).speed(1));
                ui.label("Step:");
                ui.add(egui::DragValue::new(&mut sp.frame_step).speed(1).range(1_u32..=100_u32));
            });
            ui.horizontal(|ui| {
                ui.label("FPS:");
                ui.add(egui::DragValue::new(&mut sp.fps).speed(1).range(1_u32..=240_u32));
                ui.label("/");
                ui.add(egui::DragValue::new(&mut sp.fps_base).speed(1).range(1_u32..=1001_u32));
            });

            ui.separator();
            ui.label(egui::RichText::new("Units").strong());
            egui::ComboBox::from_label("System")
                .selected_text(unit_system_label(sp.unit_system))
                .show_ui(ui, |ui| {
                    for s in [UnitSystem::Metric, UnitSystem::Imperial, UnitSystem::None] {
                        ui.selectable_value(&mut sp.unit_system, s, unit_system_label(s));
                    }
                });
            egui::ComboBox::from_label("Length")
                .selected_text(sp.length_unit.label())
                .show_ui(ui, |ui| {
                    for lu in ALL_LENGTH_UNITS {
                        ui.selectable_value(&mut sp.length_unit, *lu, lu.label());
                    }
                });

            ui.separator();
            ui.label(egui::RichText::new("Gravity").strong());
            ui.checkbox(&mut sp.gravity_enabled, "Enable Gravity");
            if sp.gravity_enabled {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut sp.gravity[0]).speed(0.1).prefix("X: "));
                    ui.add(egui::DragValue::new(&mut sp.gravity[1]).speed(0.1).prefix("Y: "));
                    ui.add(egui::DragValue::new(&mut sp.gravity[2]).speed(0.1).prefix("Z: "));
                });
            }

            ui.separator();
            ui.label(egui::RichText::new("Background").strong());
            ui.color_edit_button_rgba_unmultiplied(&mut sp.background_color);

            ui.separator();
            ui.label(egui::RichText::new("Audio").strong());
            ui.add(egui::Slider::new(&mut sp.audio_volume, 0.0..=2.0).text("Volume"));
            ui.checkbox(&mut sp.audio_muted, "Muted");
        });
}

pub fn draw_output_properties_section(state: &mut AppState, ui: &mut Ui) {
    egui::CollapsingHeader::new("Output Properties")
        .default_open(false)
        .show(ui, |ui| {
            let op = &mut state.output_properties;

            ui.label(egui::RichText::new("Resolution").strong());
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut op.resolution_x).speed(1).range(1_u32..=16384_u32).prefix("W: ").suffix("px"));
                ui.add(egui::DragValue::new(&mut op.resolution_y).speed(1).range(1_u32..=16384_u32).prefix("H: ").suffix("px"));
            });
            ui.add(egui::Slider::new(&mut op.resolution_percent, 1..=200).text("Scale %"));
            let (w, h) = op.effective_resolution();
            ui.label(format!("Effective: {w} × {h} px"));

            ui.separator();
            ui.label(egui::RichText::new("Format").strong());
            egui::ComboBox::from_label("Container")
                .selected_text(op.format.label())
                .show_ui(ui, |ui| {
                    for f in ALL_OUTPUT_FORMATS {
                        ui.selectable_value(&mut op.format, *f, f.label());
                    }
                });
            if !op.format.is_video() {
                ui.checkbox(&mut op.save_alpha, "Save Alpha");
                if matches!(op.format, OutputFormat::Jpeg | OutputFormat::WebP) {
                    ui.add(egui::Slider::new(&mut op.quality, 1..=100).text("Quality"));
                }
            }

            ui.separator();
            ui.label(egui::RichText::new("Output Path").strong());
            ui.text_edit_singleline(&mut op.output_path);
        });
}

pub fn draw_render_passes_section(state: &mut AppState, ui: &mut Ui) {
    use geo_kernel::RenderAovKind;
    egui::CollapsingHeader::new("Render Passes (AOVs)")
        .default_open(false)
        .show(ui, |ui| {
            let enabled = &mut state.production_render.enabled_aovs;

            ui.label(egui::RichText::new("Primary").strong());
            draw_aov_toggle(ui, enabled, RenderAovKind::Beauty, "Beauty");
            draw_aov_toggle(ui, enabled, RenderAovKind::Albedo, "Albedo");
            draw_aov_toggle(ui, enabled, RenderAovKind::Normal, "Normal");
            draw_aov_toggle(ui, enabled, RenderAovKind::Depth, "Depth (Z)");
            draw_aov_toggle(ui, enabled, RenderAovKind::Emission, "Emission");

            ui.separator();
            ui.label(egui::RichText::new("Lighting").strong());
            draw_aov_toggle(ui, enabled, RenderAovKind::DiffuseDirect,     "Diffuse Direct");
            draw_aov_toggle(ui, enabled, RenderAovKind::DiffuseIndirect,   "Diffuse Indirect");
            draw_aov_toggle(ui, enabled, RenderAovKind::DiffuseColor,      "Diffuse Color");
            draw_aov_toggle(ui, enabled, RenderAovKind::SpecularDirect,    "Specular Direct");
            draw_aov_toggle(ui, enabled, RenderAovKind::SpecularIndirect,  "Specular Indirect");
            draw_aov_toggle(ui, enabled, RenderAovKind::SpecularColor,     "Specular Color");
            draw_aov_toggle(ui, enabled, RenderAovKind::TransmissionDirect,  "Transmission Direct");
            draw_aov_toggle(ui, enabled, RenderAovKind::TransmissionIndirect,"Transmission Indirect");
            draw_aov_toggle(ui, enabled, RenderAovKind::VolumeDirect,     "Volume Direct");
            draw_aov_toggle(ui, enabled, RenderAovKind::VolumeIndirect,   "Volume Indirect");

            ui.separator();
            ui.label(egui::RichText::new("Utility").strong());
            draw_aov_toggle(ui, enabled, RenderAovKind::AmbientOcclusion, "Ambient Occlusion");
            draw_aov_toggle(ui, enabled, RenderAovKind::Shadow,           "Shadow");
            draw_aov_toggle(ui, enabled, RenderAovKind::Mist,             "Mist");
            draw_aov_toggle(ui, enabled, RenderAovKind::ObjectId,         "Object ID");
            draw_aov_toggle(ui, enabled, RenderAovKind::MaterialId,       "Material ID");
            draw_aov_toggle(ui, enabled, RenderAovKind::Cryptomatte,      "Cryptomatte");
            draw_aov_toggle(ui, enabled, RenderAovKind::Uv,               "UV");
            draw_aov_toggle(ui, enabled, RenderAovKind::MotionVector,     "Motion Vector");
            draw_aov_toggle(ui, enabled, RenderAovKind::Position,         "Position");
        });
}

fn draw_aov_toggle(ui: &mut Ui, enabled: &mut Vec<geo_kernel::RenderAovKind>, kind: geo_kernel::RenderAovKind, label: &str) {
    let mut on = enabled.contains(&kind);
    if ui.checkbox(&mut on, label).changed() {
        if on { enabled.push(kind); } else { enabled.retain(|k| *k != kind); }
    }
}

fn unit_system_label(s: UnitSystem) -> &'static str {
    match s { UnitSystem::Metric => "Metric", UnitSystem::Imperial => "Imperial", UnitSystem::None => "None" }
}

const ALL_LENGTH_UNITS: &[LengthUnit] = &[
    LengthUnit::Kilometers, LengthUnit::Meters, LengthUnit::Centimeters,
    LengthUnit::Millimeters, LengthUnit::Micrometers,
    LengthUnit::Miles, LengthUnit::Feet, LengthUnit::Inches, LengthUnit::Thou,
];

const ALL_OUTPUT_FORMATS: &[OutputFormat] = &[
    OutputFormat::Png, OutputFormat::Jpeg, OutputFormat::OpenExr,
    OutputFormat::OpenExrMultiLayer, OutputFormat::Tiff, OutputFormat::Bmp,
    OutputFormat::WebP, OutputFormat::Hdr,
    OutputFormat::Mp4H264, OutputFormat::MkvH265, OutputFormat::WebMVp9,
    OutputFormat::AvifSequence,
];
