//! Node metadata (title, sockets, header colour, inline controls) for all 33 shader node types.

use graph_engine::{
    GradientType, MathOp, MixBlendType, ShaderNodeKind, VoronoiFeature, WaveType,
};

// ─── Node title ───────────────────────────────────────────────────────────────

#[must_use]
pub fn node_title(kind: &ShaderNodeKind) -> &'static str {
    match kind {
        // Original
        ShaderNodeKind::PrincipledBsdf { .. } => "Principled BSDF",
        ShaderNodeKind::MixShader { .. } => "Mix Shader",
        ShaderNodeKind::ColorRamp { .. } => "Color Ramp",
        ShaderNodeKind::Mapping { .. } => "Mapping",
        ShaderNodeKind::TextureCoordinate => "Texture Coord",
        ShaderNodeKind::ImageTexture { .. } => "Image Texture",
        ShaderNodeKind::Bump { .. } => "Bump",
        ShaderNodeKind::NormalMap { .. } => "Normal Map",
        ShaderNodeKind::WorldShader { .. } => "World Shader",
        ShaderNodeKind::Fresnel { .. } => "Fresnel",
        ShaderNodeKind::Value(_) => "Value",
        ShaderNodeKind::Rgb(_) => "RGB Color",
        ShaderNodeKind::MaterialOutput => "Material Output",
        // BSDF (v1.138.0)
        ShaderNodeKind::GlassBsdf { .. } => "Glass BSDF",
        ShaderNodeKind::TransparentBsdf { .. } => "Transparent BSDF",
        ShaderNodeKind::GlossyBsdf { .. } => "Glossy BSDF",
        ShaderNodeKind::Emission { .. } => "Emission",
        ShaderNodeKind::SubsurfaceScattering { .. } => "Subsurface Scatter",
        ShaderNodeKind::VolumeScatter { .. } => "Volume Scatter",
        ShaderNodeKind::VolumeAbsorption { .. } => "Volume Absorption",
        // Texture (v1.138.0)
        ShaderNodeKind::NoiseTexture { .. } => "Noise Texture",
        ShaderNodeKind::VoronoiTexture { .. } => "Voronoi Texture",
        ShaderNodeKind::WaveTexture { .. } => "Wave Texture",
        ShaderNodeKind::CheckerTexture { .. } => "Checker Texture",
        ShaderNodeKind::GradientTexture { .. } => "Gradient Texture",
        ShaderNodeKind::SkyTexture { .. } => "Sky Texture",
        // Utility (v1.138.0)
        ShaderNodeKind::MathNode { .. } => "Math",
        ShaderNodeKind::RgbToBw => "RGB to BW",
        ShaderNodeKind::MixRgb { .. } => "Mix RGB",
        ShaderNodeKind::RgbCurves { .. } => "RGB Curves",
        ShaderNodeKind::HueSatValue { .. } => "Hue/Sat/Value",
        ShaderNodeKind::AmbientOcclusion { .. } => "Ambient Occlusion",
        ShaderNodeKind::Displacement { .. } => "Displacement",
    }
}

// ─── Node sockets (inputs, outputs) ──────────────────────────────────────────

#[must_use]
pub fn node_sockets(kind: &ShaderNodeKind) -> (&'static [&'static str], &'static [&'static str]) {
    match kind {
        // Original
        ShaderNodeKind::PrincipledBsdf { .. } => {
            (&["Base Color", "Metallic", "Roughness", "Normal"], &["BSDF"])
        }
        ShaderNodeKind::MixShader { .. } => (&["Factor", "Shader A", "Shader B"], &["Shader"]),
        ShaderNodeKind::ColorRamp { .. } => (&["Fac"], &["Color"]),
        ShaderNodeKind::Mapping { .. } => (&["Vector"], &["Vector"]),
        ShaderNodeKind::TextureCoordinate => (&[], &["UV"]),
        ShaderNodeKind::ImageTexture { .. } => (&["Vector"], &["Color"]),
        ShaderNodeKind::Bump { .. } => (&["Height"], &["Normal"]),
        ShaderNodeKind::NormalMap { .. } => (&["Color"], &["Normal"]),
        ShaderNodeKind::WorldShader { .. } => (&[], &["Background"]),
        ShaderNodeKind::Fresnel { .. } => (&[], &["Fac"]),
        ShaderNodeKind::Value(_) => (&[], &["Value"]),
        ShaderNodeKind::Rgb(_) => (&[], &["Color"]),
        ShaderNodeKind::MaterialOutput => (&["Surface"], &[]),
        // BSDF (v1.138.0)
        ShaderNodeKind::GlassBsdf { .. } => (&["Color", "Roughness", "IOR"], &["BSDF"]),
        ShaderNodeKind::TransparentBsdf { .. } => (&["Color"], &["BSDF"]),
        ShaderNodeKind::GlossyBsdf { .. } => (&["Color", "Roughness"], &["BSDF"]),
        ShaderNodeKind::Emission { .. } => (&["Color", "Strength"], &["Emission"]),
        ShaderNodeKind::SubsurfaceScattering { .. } => (&["Color", "Scale"], &["BSSRDF"]),
        ShaderNodeKind::VolumeScatter { .. } => (&["Color", "Density"], &["Volume"]),
        ShaderNodeKind::VolumeAbsorption { .. } => (&["Color", "Density"], &["Volume"]),
        // Texture (v1.138.0)
        ShaderNodeKind::NoiseTexture { .. } => (&["Vector"], &["Color", "Fac"]),
        ShaderNodeKind::VoronoiTexture { .. } => (&["Vector"], &["Color", "Distance"]),
        ShaderNodeKind::WaveTexture { .. } => (&["Vector"], &["Color", "Fac"]),
        ShaderNodeKind::CheckerTexture { .. } => (&["Color1", "Color2", "Scale"], &["Color", "Fac"]),
        ShaderNodeKind::GradientTexture { .. } => (&["Vector"], &["Color", "Fac"]),
        ShaderNodeKind::SkyTexture { .. } => (&[], &["Color"]),
        // Utility (v1.138.0)
        ShaderNodeKind::MathNode { .. } => (&["Value", "Value"], &["Value"]),
        ShaderNodeKind::RgbToBw => (&["Color"], &["Val"]),
        ShaderNodeKind::MixRgb { .. } => (&["Fac", "Color1", "Color2"], &["Color"]),
        ShaderNodeKind::RgbCurves { .. } => (&["Color"], &["Color"]),
        ShaderNodeKind::HueSatValue { .. } => (&["Color", "Fac"], &["Color"]),
        ShaderNodeKind::AmbientOcclusion { .. } => (&[], &["AO", "Color"]),
        ShaderNodeKind::Displacement { .. } => (&["Height"], &["Displacement"]),
    }
}

// ─── Header colour ────────────────────────────────────────────────────────────

#[must_use]
pub fn node_header_color(kind: &ShaderNodeKind) -> egui::Color32 {
    match kind {
        // Green — BSDF shaders
        ShaderNodeKind::PrincipledBsdf { .. }
        | ShaderNodeKind::MixShader { .. }
        | ShaderNodeKind::GlassBsdf { .. }
        | ShaderNodeKind::TransparentBsdf { .. }
        | ShaderNodeKind::GlossyBsdf { .. }
        | ShaderNodeKind::SubsurfaceScattering { .. } => egui::Color32::from_rgb(48, 128, 86),
        // Orange-red — emission / volume
        ShaderNodeKind::Emission { .. }
        | ShaderNodeKind::VolumeScatter { .. }
        | ShaderNodeKind::VolumeAbsorption { .. } => egui::Color32::from_rgb(192, 72, 50),
        // Deep red — output / world
        ShaderNodeKind::MaterialOutput | ShaderNodeKind::WorldShader { .. } => {
            egui::Color32::from_rgb(138, 52, 58)
        }
        // Amber — texture / colour sources
        ShaderNodeKind::ColorRamp { .. }
        | ShaderNodeKind::ImageTexture { .. }
        | ShaderNodeKind::Rgb(_)
        | ShaderNodeKind::NoiseTexture { .. }
        | ShaderNodeKind::VoronoiTexture { .. }
        | ShaderNodeKind::WaveTexture { .. }
        | ShaderNodeKind::CheckerTexture { .. }
        | ShaderNodeKind::GradientTexture { .. }
        | ShaderNodeKind::SkyTexture { .. } => egui::Color32::from_rgb(165, 118, 42),
        // Purple — normal / bump / displacement
        ShaderNodeKind::Bump { .. }
        | ShaderNodeKind::NormalMap { .. }
        | ShaderNodeKind::Displacement { .. } => egui::Color32::from_rgb(92, 74, 156),
        // Blue-grey — utility / math
        _ => egui::Color32::from_rgb(66, 98, 138),
    }
}

// ─── Inline node controls ─────────────────────────────────────────────────────

/// Draws the compact parameter controls inside a shader node card.
/// Returns `true` when any value changed.
pub fn draw_node_inline_controls(ui: &mut egui::Ui, kind: &mut ShaderNodeKind) -> bool {
    let mut changed = false;
    match kind {
        // ── Original ─────────────────────────────────────────────────────────
        ShaderNodeKind::PrincipledBsdf {
            base_color,
            metallic,
            roughness,
            ..
        } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(base_color).changed();
                changed |= ui
                    .add(egui::DragValue::new(metallic).speed(0.02).range(0.0..=1.0).prefix("M:"))
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"),
                    )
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
                    .add(
                        egui::DragValue::new(sun_intensity)
                            .speed(0.05)
                            .range(0.0..=10.0)
                            .prefix("Sun:"),
                    )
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
                    .add(
                        egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"),
                    )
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
                    .add(
                        egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"),
                    )
                    .changed();
            });
        }
        ShaderNodeKind::Emission { color, strength } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(strength)
                            .speed(0.1)
                            .range(0.0..=100.0)
                            .prefix("Str:"),
                    )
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
                    .add(
                        egui::DragValue::new(density).speed(0.05).range(0.0..=10.0).prefix("D:"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(anisotropy)
                            .speed(0.02)
                            .range(-1.0..=1.0)
                            .prefix("G:"),
                    )
                    .changed();
            });
        }
        ShaderNodeKind::VolumeAbsorption { color, density } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(density).speed(0.05).range(0.0..=10.0).prefix("D:"),
                    )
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
                    .add(
                        egui::DragValue::new(roughness)
                            .speed(0.02)
                            .range(0.0..=1.0)
                            .prefix("R:"),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(distortion)
                            .speed(0.05)
                            .range(0.0..=5.0)
                            .prefix("Dist:"),
                    )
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
                    .add(
                        egui::DragValue::new(distortion)
                            .speed(0.05)
                            .range(0.0..=5.0)
                            .prefix("Dist:"),
                    )
                    .changed();
                egui::ComboBox::from_id_salt("wave_type")
                    .selected_text(if *wave_type == WaveType::Bands { "Bands" } else { "Rings" })
                    .show_ui(ui, |ui| {
                        changed |=
                            ui.selectable_value(wave_type, WaveType::Bands, "Bands").changed();
                        changed |=
                            ui.selectable_value(wave_type, WaveType::Rings, "Rings").changed();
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
                        changed |=
                            ui.selectable_value(gradient_type, variant, label).changed();
                    }
                });
        }
        ShaderNodeKind::SkyTexture { turbidity, .. } => {
            changed |= ui
                .add(
                    egui::DragValue::new(turbidity)
                        .speed(0.1)
                        .range(1.0..=10.0)
                        .prefix("Turbidity:"),
                )
                .changed();
        }
        // ── Utility (v1.138.0) ───────────────────────────────────────────────
        ShaderNodeKind::MathNode { operation, value1, value2, clamp_result } => {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("math_op")
                    .selected_text(math_op_label(*operation))
                    .show_ui(ui, |ui| {
                        for (label, variant) in math_op_items() {
                            changed |=
                                ui.selectable_value(operation, *variant, *label).changed();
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
                            changed |=
                                ui.selectable_value(blend_type, *variant, *label).changed();
                        }
                    });
                changed |= ui
                    .add(egui::Slider::new(factor, 0.0..=1.0).text("Fac"))
                    .changed();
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
                    .add(
                        egui::DragValue::new(saturation).speed(0.02).range(0.0..=2.0).prefix("S:"),
                    )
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
                    .add(
                        egui::DragValue::new(distance).speed(0.05).range(0.0..=10.0).prefix("D:"),
                    )
                    .changed();
            });
        }
        ShaderNodeKind::Displacement { scale, midlevel } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.05).range(0.0..=10.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(midlevel).speed(0.02).range(0.0..=1.0).prefix("Mid:"),
                    )
                    .changed();
            });
        }
        ShaderNodeKind::TextureCoordinate | ShaderNodeKind::MaterialOutput => {}
    }
    changed
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn math_op_label(op: MathOp) -> &'static str {
    match op {
        MathOp::Add => "Add",
        MathOp::Subtract => "Subtract",
        MathOp::Multiply => "Multiply",
        MathOp::Divide => "Divide",
        MathOp::Power => "Power",
        MathOp::Log => "Log",
        MathOp::Sqrt => "Sqrt",
        MathOp::Abs => "Abs",
        MathOp::Round => "Round",
        MathOp::Floor => "Floor",
        MathOp::Ceil => "Ceil",
        MathOp::Fraction => "Fraction",
        MathOp::Modulo => "Modulo",
        MathOp::Minimum => "Minimum",
        MathOp::Maximum => "Maximum",
        MathOp::Sin => "Sin",
        MathOp::Cos => "Cos",
        MathOp::Tan => "Tan",
        MathOp::Arcsin => "Arcsin",
        MathOp::Arccos => "Arccos",
        MathOp::Arctan => "Arctan",
        MathOp::Arctan2 => "Arctan2",
        MathOp::Sign => "Sign",
        MathOp::Wrap => "Wrap",
    }
}

fn math_op_items() -> &'static [(&'static str, MathOp)] {
    &[
        ("Add", MathOp::Add),
        ("Subtract", MathOp::Subtract),
        ("Multiply", MathOp::Multiply),
        ("Divide", MathOp::Divide),
        ("Power", MathOp::Power),
        ("Log", MathOp::Log),
        ("Sqrt", MathOp::Sqrt),
        ("Abs", MathOp::Abs),
        ("Round", MathOp::Round),
        ("Floor", MathOp::Floor),
        ("Ceil", MathOp::Ceil),
        ("Fraction", MathOp::Fraction),
        ("Modulo", MathOp::Modulo),
        ("Minimum", MathOp::Minimum),
        ("Maximum", MathOp::Maximum),
        ("Sin", MathOp::Sin),
        ("Cos", MathOp::Cos),
        ("Tan", MathOp::Tan),
        ("Arcsin", MathOp::Arcsin),
        ("Arccos", MathOp::Arccos),
        ("Arctan", MathOp::Arctan),
        ("Arctan2", MathOp::Arctan2),
        ("Sign", MathOp::Sign),
        ("Wrap", MathOp::Wrap),
    ]
}

fn blend_type_label(b: MixBlendType) -> &'static str {
    match b {
        MixBlendType::Mix => "Mix",
        MixBlendType::Add => "Add",
        MixBlendType::Subtract => "Subtract",
        MixBlendType::Multiply => "Multiply",
        MixBlendType::Screen => "Screen",
        MixBlendType::Divide => "Divide",
        MixBlendType::Difference => "Difference",
        MixBlendType::Darken => "Darken",
        MixBlendType::Lighten => "Lighten",
        MixBlendType::Overlay => "Overlay",
        MixBlendType::Dodge => "Dodge",
        MixBlendType::Burn => "Burn",
        MixBlendType::HueBlend => "Hue",
        MixBlendType::SaturationBlend => "Saturation",
        MixBlendType::ColorBlend => "Color",
        MixBlendType::ValueBlend => "Value",
    }
}

fn blend_type_items() -> &'static [(&'static str, MixBlendType)] {
    &[
        ("Mix", MixBlendType::Mix),
        ("Add", MixBlendType::Add),
        ("Subtract", MixBlendType::Subtract),
        ("Multiply", MixBlendType::Multiply),
        ("Screen", MixBlendType::Screen),
        ("Divide", MixBlendType::Divide),
        ("Difference", MixBlendType::Difference),
        ("Darken", MixBlendType::Darken),
        ("Lighten", MixBlendType::Lighten),
        ("Overlay", MixBlendType::Overlay),
        ("Dodge", MixBlendType::Dodge),
        ("Burn", MixBlendType::Burn),
        ("Hue", MixBlendType::HueBlend),
        ("Saturation", MixBlendType::SaturationBlend),
        ("Color", MixBlendType::ColorBlend),
        ("Value", MixBlendType::ValueBlend),
    ]
}
