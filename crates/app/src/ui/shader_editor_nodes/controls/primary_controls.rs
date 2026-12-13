//! Inline parameter controls drawn inside each shader node card.

use graph_engine::{
    GradientType, ShaderNodeKind,
    VoronoiFeature, WaveType,
};

use super::extended_controls::{blend_type_items, blend_type_label, draw_extended_node_controls, math_op_items, math_op_label};

/// Draws the compact parameter controls inside a shader node card.
/// Returns `true` when any value changed.
pub fn draw_node_inline_controls(ui: &mut egui::Ui, kind: &mut ShaderNodeKind) -> bool {
    let mut changed = false;
    match kind {
        // ── Original ─────────────────────────────────────────────────────────
        ShaderNodeKind::PrincipledBsdf { base_color, metallic, roughness, .. } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(base_color).changed();
                changed |= ui
                    .add(egui::DragValue::new(metallic).speed(0.02).range(0.0..=1.0).prefix("M:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
            });
        }
        ShaderNodeKind::MixShader { factor } => {
            changed |= ui.add(egui::Slider::new(factor, 0.0..=1.0).text("Fac")).changed();
        }
        ShaderNodeKind::Fresnel { ior } => {
            changed |= ui
                .add(egui::DragValue::new(ior).speed(0.02).range(1.0..=3.0).prefix("IOR: "))
                .changed();
        }
        ShaderNodeKind::Value(v) => {
            changed |= ui.add(egui::DragValue::new(v).speed(0.02)).changed();
        }
        ShaderNodeKind::Rgb(c) => {
            changed |= ui.color_edit_button_rgba_unmultiplied(c).changed();
        }
        ShaderNodeKind::Bump { strength, .. } | ShaderNodeKind::NormalMap { strength, .. } => {
            changed |= ui
                .add(egui::Slider::new(strength, 0.0..=2.0).text("Str"))
                .changed();
        }
        ShaderNodeKind::WorldShader { sky_top, sun_intensity, .. } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgb(sky_top).changed();
                changed |= ui
                    .add(egui::DragValue::new(sun_intensity).speed(0.05).range(0.0..=10.0).prefix("Sun:"))
                    .changed();
            });
        }
        ShaderNodeKind::Mapping { scale, .. } => {
            changed |= ui
                .add(egui::DragValue::new(&mut scale[0]).speed(0.05).prefix("Scale:"))
                .changed();
        }
        ShaderNodeKind::ImageTexture { path } => {
            changed |= ui.text_edit_singleline(path).changed();
        }
        ShaderNodeKind::ColorRamp { stops } => {
            if let Some((_, c)) = stops.last_mut() {
                changed |= ui.color_edit_button_rgba_unmultiplied(c).changed();
            }
        }
        // ── BSDF (v1.138.0) ─────────────────────────────────────────────────
        ShaderNodeKind::GlassBsdf { color, roughness, ior } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(ior).speed(0.02).range(1.0..=3.0).prefix("IOR:"))
                    .changed();
            });
        }
        ShaderNodeKind::TransparentBsdf { color } => {
            changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
        }
        ShaderNodeKind::GlossyBsdf { color, roughness } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
            });
        }
        ShaderNodeKind::Emission { color, strength } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(strength).speed(0.1).range(0.0..=100.0).prefix("Str:"))
                    .changed();
            });
        }
        ShaderNodeKind::SubsurfaceScattering { color, scale, .. } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.02).range(0.0..=1.0).prefix("Sc:"))
                    .changed();
            });
        }
        ShaderNodeKind::VolumeScatter { color, density, anisotropy } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(density).speed(0.05).range(0.0..=10.0).prefix("D:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(anisotropy).speed(0.02).range(-1.0..=1.0).prefix("G:"))
                    .changed();
            });
        }
        ShaderNodeKind::VolumeAbsorption { color, density } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(density).speed(0.05).range(0.0..=10.0).prefix("D:"))
                    .changed();
            });
        }
        // ── Texture (v1.138.0) ───────────────────────────────────────────────
        ShaderNodeKind::NoiseTexture { scale, detail, roughness, distortion } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(detail).speed(0.1).range(0.0..=16.0).prefix("D:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(distortion).speed(0.05).range(0.0..=5.0).prefix("Dist:"))
                    .changed();
            });
        }
        ShaderNodeKind::VoronoiTexture { scale, feature } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                egui::ComboBox::from_id_salt("voronoi_feat")
                    .selected_text(match feature {
                        VoronoiFeature::F1 => "F1",
                        VoronoiFeature::F2 => "F2",
                        VoronoiFeature::SmoothF1 => "Smooth",
                        VoronoiFeature::Distance => "Dist",
                        VoronoiFeature::Color => "Color",
                    })
                    .show_ui(ui, |ui| {
                        for (label, variant) in [
                            ("F1", VoronoiFeature::F1),
                            ("F2", VoronoiFeature::F2),
                            ("Smooth", VoronoiFeature::SmoothF1),
                            ("Distance", VoronoiFeature::Distance),
                            ("Color", VoronoiFeature::Color),
                        ] {
                            changed |= ui.selectable_value(feature, variant, label).changed();
                        }
                    });
            });
        }
        ShaderNodeKind::WaveTexture { scale, distortion, wave_type, .. } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(distortion).speed(0.05).range(0.0..=5.0).prefix("Dist:"))
                    .changed();
                egui::ComboBox::from_id_salt("wave_type")
                    .selected_text(if *wave_type == WaveType::Bands { "Bands" } else { "Rings" })
                    .show_ui(ui, |ui| {
                        changed |= ui.selectable_value(wave_type, WaveType::Bands, "Bands").changed();
                        changed |= ui.selectable_value(wave_type, WaveType::Rings, "Rings").changed();
                    });
            });
        }
        ShaderNodeKind::CheckerTexture { color1, color2, scale } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color1).changed();
                changed |= ui.color_edit_button_rgba_unmultiplied(color2).changed();
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.1..=20.0).prefix("Sc:"))
                    .changed();
            });
        }
        ShaderNodeKind::GradientTexture { gradient_type } => {
            egui::ComboBox::from_id_salt("gradient_type")
                .selected_text(match gradient_type {
                    GradientType::Linear => "Linear",
                    GradientType::Quadratic => "Quadratic",
                    GradientType::Easing => "Easing",
                    GradientType::Diagonal => "Diagonal",
                    GradientType::Spherical => "Spherical",
                    GradientType::Radial => "Radial",
                })
                .show_ui(ui, |ui| {
                    for (label, variant) in [
                        ("Linear", GradientType::Linear),
                        ("Quadratic", GradientType::Quadratic),
                        ("Easing", GradientType::Easing),
                        ("Diagonal", GradientType::Diagonal),
                        ("Spherical", GradientType::Spherical),
                        ("Radial", GradientType::Radial),
                    ] {
                        changed |= ui.selectable_value(gradient_type, variant, label).changed();
                    }
                });
        }
        ShaderNodeKind::SkyTexture { turbidity, .. } => {
            changed |= ui
                .add(egui::DragValue::new(turbidity).speed(0.1).range(1.0..=10.0).prefix("Turbidity:"))
                .changed();
        }
        // ── Utility (v1.138.0) ───────────────────────────────────────────────
        ShaderNodeKind::MathNode { operation, value1, value2, clamp_result } => {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("math_op")
                    .selected_text(math_op_label(*operation))
                    .show_ui(ui, |ui| {
                        for (label, variant) in math_op_items() {
                            changed |= ui.selectable_value(operation, *variant, *label).changed();
                        }
                    });
                changed |= ui.add(egui::DragValue::new(value1).speed(0.05)).changed();
                changed |= ui.add(egui::DragValue::new(value2).speed(0.05)).changed();
                changed |= ui.checkbox(clamp_result, "Clamp").changed();
            });
        }
        ShaderNodeKind::RgbToBw => {}
        ShaderNodeKind::MixRgb { blend_type, factor } => {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("mix_blend")
                    .selected_text(blend_type_label(*blend_type))
                    .show_ui(ui, |ui| {
                        for (label, variant) in blend_type_items() {
                            changed |= ui.selectable_value(blend_type, *variant, *label).changed();
                        }
                    });
                changed |= ui.add(egui::Slider::new(factor, 0.0..=1.0).text("Fac")).changed();
            });
        }
        ShaderNodeKind::RgbCurves { points } => {
            if points.is_empty() {
                if ui.button("Init curve").clicked() {
                    *points = vec![(0.0, 0.0), (1.0, 1.0)];
                    changed = true;
                }
            } else if let Some((_, v)) = points.last_mut() {
                changed |= ui
                    .add(egui::DragValue::new(v).speed(0.02).range(0.0..=1.0).prefix("Hi:"))
                    .changed();
            }
        }
        ShaderNodeKind::HueSatValue { hue, saturation, value, .. } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(hue).speed(0.01).range(-1.0..=1.0).prefix("H:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(saturation).speed(0.02).range(0.0..=2.0).prefix("S:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(value).speed(0.02).range(0.0..=2.0).prefix("V:"))
                    .changed();
            });
        }
        ShaderNodeKind::AmbientOcclusion { samples, distance } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(samples).range(1..=64_u32).prefix("N:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(distance).speed(0.05).range(0.0..=10.0).prefix("D:"))
                    .changed();
            });
        }
        ShaderNodeKind::Displacement { scale, midlevel } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.05).range(0.0..=10.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(midlevel).speed(0.02).range(0.0..=1.0).prefix("Mid:"))
                    .changed();
            });
        }
        ShaderNodeKind::TextureCoordinate | ShaderNodeKind::MaterialOutput => {}

        // ── Additional BSDF (v1.141.0) ───────────────────────────────────────
        other => changed |= draw_extended_node_controls(ui, other),
    }
    changed
}
