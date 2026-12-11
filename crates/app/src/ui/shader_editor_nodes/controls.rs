//! Inline parameter controls drawn inside each shader node card.

use graph_engine::{
    BooleanMathOp, GradientType, MathOp, MixBlendType, ShaderNodeKind, VectorMathOp,
    VoronoiFeature, WaveType,
};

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
        ShaderNodeKind::AddShader => {}
        ShaderNodeKind::TranslucentBsdf { color } => {
            changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
        }
        ShaderNodeKind::RefractionBsdf { color, roughness, ior } => {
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
        ShaderNodeKind::AnisotropicBsdf { color, roughness, anisotropy, rotation } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(anisotropy).speed(0.02).range(-1.0..=1.0).prefix("A:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(rotation).speed(0.01).range(0.0..=1.0).prefix("Rot:"))
                    .changed();
            });
        }
        ShaderNodeKind::VelvetBsdf { color, sigma } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(sigma).speed(0.02).range(0.0..=1.0).prefix("σ:"))
                    .changed();
            });
        }
        ShaderNodeKind::ToonBsdf { color, size, smooth } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(size).speed(0.01).range(0.0..=1.0).prefix("Size:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(smooth).speed(0.01).range(0.0..=1.0).prefix("Sm:"))
                    .changed();
            });
        }
        ShaderNodeKind::HairBsdf { color, roughness, offset } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(roughness).speed(0.02).range(0.0..=1.0).prefix("R:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(offset).speed(0.01).range(-0.5..=0.5).prefix("Ofs:"))
                    .changed();
            });
        }
        ShaderNodeKind::PrincipledVolume { color, density, anisotropy, absorption_color } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
                changed |= ui
                    .add(egui::DragValue::new(density).speed(0.05).range(0.0..=10.0).prefix("D:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(anisotropy).speed(0.02).range(-1.0..=1.0).prefix("G:"))
                    .changed();
                changed |= ui.color_edit_button_rgba_unmultiplied(absorption_color).changed();
            });
        }

        // ── Additional textures (v1.141.0) ───────────────────────────────────
        ShaderNodeKind::MusgraveTexture { scale, detail, dimension, lacunarity } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(detail).speed(0.1).range(0.0..=16.0).prefix("D:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(dimension).speed(0.02).range(0.0..=2.0).prefix("Dim:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(lacunarity).speed(0.1).range(1.0..=8.0).prefix("Lac:"))
                    .changed();
            });
        }
        ShaderNodeKind::BrickTexture { color1, color2, mortar, scale, mortar_size } => {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_rgba_unmultiplied(color1).changed();
                changed |= ui.color_edit_button_rgba_unmultiplied(color2).changed();
                changed |= ui.color_edit_button_rgba_unmultiplied(mortar).changed();
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(mortar_size).speed(0.005).range(0.0..=0.5).prefix("M:"))
                    .changed();
            });
        }
        ShaderNodeKind::MagicTexture { depth, scale, distortion } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(depth).range(0..=10_u32).prefix("Dep:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(scale).speed(0.1).range(0.0..=50.0).prefix("Sc:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(distortion).speed(0.05).range(0.0..=5.0).prefix("Dist:"))
                    .changed();
            });
        }
        ShaderNodeKind::WhiteNoiseTexture => {}
        ShaderNodeKind::PointDensityTexture { radius } => {
            changed |= ui
                .add(egui::DragValue::new(radius).speed(0.01).range(0.001..=5.0).prefix("R:"))
                .changed();
        }
        ShaderNodeKind::IesTexture { strength } => {
            changed |= ui
                .add(egui::DragValue::new(strength).speed(0.1).range(0.0..=1000.0).prefix("Str:"))
                .changed();
        }

        // ── Input / info (v1.141.0) ──────────────────────────────────────────
        ShaderNodeKind::LayerWeight { blend } => {
            changed |= ui
                .add(egui::Slider::new(blend, 0.0..=1.0).text("Blend"))
                .changed();
        }
        ShaderNodeKind::LightPath
        | ShaderNodeKind::ObjectInfo
        | ShaderNodeKind::ParticleInfo
        | ShaderNodeKind::CameraData
        | ShaderNodeKind::Tangent => {}
        ShaderNodeKind::Attribute { name } => {
            changed |= ui.text_edit_singleline(name).changed();
        }

        // ── Color / utility (v1.141.0) ───────────────────────────────────────
        ShaderNodeKind::BrightContrast { bright, contrast } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(bright).speed(0.1).range(-100.0..=100.0).prefix("Br:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(contrast).speed(0.1).range(-100.0..=100.0).prefix("Co:"))
                    .changed();
            });
        }
        ShaderNodeKind::Gamma { gamma } => {
            changed |= ui
                .add(egui::DragValue::new(gamma).speed(0.05).range(0.1..=10.0).prefix("γ:"))
                .changed();
        }
        ShaderNodeKind::InvertColor { factor } => {
            changed |= ui
                .add(egui::Slider::new(factor, 0.0..=1.0).text("Fac"))
                .changed();
        }
        ShaderNodeKind::Blackbody | ShaderNodeKind::Wavelength => {}
        ShaderNodeKind::LightFalloff { strength, smooth } => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::DragValue::new(strength).speed(0.1).range(0.0..=1000.0).prefix("Str:"))
                    .changed();
                changed |= ui
                    .add(egui::DragValue::new(smooth).speed(0.01).range(0.0..=1.0).prefix("Sm:"))
                    .changed();
            });
        }
        // ── v1.147.0 nodes ────────────────────────────────────────────────────
        ShaderNodeKind::VectorMath { op } => {
            egui::ComboBox::from_id_salt("vm_op").selected_text(vector_math_op_label(*op)).show_ui(ui, |ui| {
                for candidate in VECTOR_MATH_OPS {
                    changed |= ui.selectable_value(op, *candidate, vector_math_op_label(*candidate)).changed();
                }
            });
        }
        ShaderNodeKind::MapRange { from_min, from_max, to_min, to_max, clamp } => {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::DragValue::new(from_min).speed(0.05).prefix("Fmin:")).changed();
                changed |= ui.add(egui::DragValue::new(from_max).speed(0.05).prefix("Fmax:")).changed();
                changed |= ui.add(egui::DragValue::new(to_min).speed(0.05).prefix("Tmin:")).changed();
                changed |= ui.add(egui::DragValue::new(to_max).speed(0.05).prefix("Tmax:")).changed();
                changed |= ui.checkbox(clamp, "Clamp").changed();
            });
        }
        ShaderNodeKind::BooleanMath { op } => {
            egui::ComboBox::from_id_salt("bm_op").selected_text(bool_op_label(*op)).show_ui(ui, |ui| {
                for candidate in BOOLEAN_MATH_OPS {
                    changed |= ui.selectable_value(op, *candidate, bool_op_label(*candidate)).changed();
                }
            });
        }
        ShaderNodeKind::EnvironmentTexture { path } => {
            changed |= ui.add(egui::TextEdit::singleline(path).hint_text("HDR path…")).changed();
        }
        ShaderNodeKind::RandomValue { seed } => {
            changed |= ui.add(egui::DragValue::new(seed).speed(1).prefix("Seed:")).changed();
        }
        ShaderNodeKind::VectorRotate { angle, .. } => {
            changed |= ui.add(egui::DragValue::new(angle).speed(0.02).suffix(" rad")).changed();
        }
        ShaderNodeKind::Normal { direction } => {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::DragValue::new(&mut direction[0]).speed(0.02).prefix("X:")).changed();
                changed |= ui.add(egui::DragValue::new(&mut direction[1]).speed(0.02).prefix("Y:")).changed();
                changed |= ui.add(egui::DragValue::new(&mut direction[2]).speed(0.02).prefix("Z:")).changed();
            });
        }
        ShaderNodeKind::Clamp { min, max } => {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::DragValue::new(min).speed(0.02).prefix("Min:")).changed();
                changed |= ui.add(egui::DragValue::new(max).speed(0.02).prefix("Max:")).changed();
            });
        }
        _ => {}
    }
    changed
}

// ─── Helpers (used by draw_node_inline_controls) ──────────────────────────────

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

fn vector_math_op_label(op: VectorMathOp) -> &'static str {
    match op {
        VectorMathOp::Add => "Add", VectorMathOp::Subtract => "Subtract",
        VectorMathOp::Multiply => "Multiply", VectorMathOp::Divide => "Divide",
        VectorMathOp::Scale => "Scale", VectorMathOp::Normalize => "Normalize",
        VectorMathOp::Length => "Length", VectorMathOp::Dot => "Dot Product",
        VectorMathOp::Cross => "Cross Product", VectorMathOp::Reflect => "Reflect",
        VectorMathOp::Distance => "Distance", VectorMathOp::Project => "Project",
        VectorMathOp::Wrap => "Wrap", VectorMathOp::Snap => "Snap",
        VectorMathOp::Modulo => "Modulo", VectorMathOp::Minimum => "Minimum",
        VectorMathOp::Maximum => "Maximum", VectorMathOp::Absolute => "Absolute",
        VectorMathOp::Fraction => "Fraction", VectorMathOp::Ceil => "Ceil",
        VectorMathOp::Floor => "Floor",
    }
}

const VECTOR_MATH_OPS: &[VectorMathOp] = &[
    VectorMathOp::Add, VectorMathOp::Subtract, VectorMathOp::Multiply, VectorMathOp::Divide,
    VectorMathOp::Scale, VectorMathOp::Normalize, VectorMathOp::Length, VectorMathOp::Dot,
    VectorMathOp::Cross, VectorMathOp::Reflect, VectorMathOp::Distance, VectorMathOp::Project,
    VectorMathOp::Wrap, VectorMathOp::Snap, VectorMathOp::Modulo, VectorMathOp::Minimum,
    VectorMathOp::Maximum, VectorMathOp::Absolute, VectorMathOp::Fraction, VectorMathOp::Ceil,
    VectorMathOp::Floor,
];

fn bool_op_label(op: BooleanMathOp) -> &'static str {
    match op {
        BooleanMathOp::And => "And", BooleanMathOp::Or => "Or", BooleanMathOp::Not => "Not",
        BooleanMathOp::Nand => "Nand", BooleanMathOp::Nor => "Nor", BooleanMathOp::Xor => "Xor",
        BooleanMathOp::XNor => "XNor", BooleanMathOp::Imply => "Imply",
    }
}

const BOOLEAN_MATH_OPS: &[BooleanMathOp] = &[
    BooleanMathOp::And, BooleanMathOp::Or, BooleanMathOp::Not, BooleanMathOp::Nand,
    BooleanMathOp::Nor, BooleanMathOp::Xor, BooleanMathOp::XNor, BooleanMathOp::Imply,
];
