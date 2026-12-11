//! Shader editor toolbar: add-node buttons and compile controls.

use crate::state::AppState;
use graph_engine::{
    BuiltInPreset, GradientType, MathOp, MixBlendType, ShaderNodeGraph, ShaderNodeKind,
    VoronoiFeature, WaveType,
};

use super::{apply_shader_graph_to_selection, ShaderEditorState};

pub(super) fn draw_shader_toolbar(ui: &mut egui::Ui, state: &mut AppState) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        // ── Original nodes ───────────────────────────────────────────────────
        if ui.button("+ Principled").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::PrincipledBsdf {
                base_color: [0.8, 0.8, 0.8, 1.0],
                metallic: 0.0,
                roughness: 0.45,
                emissive: 0.0,
                ior: 1.45,
                subsurface: 0.0,
                coat: 0.0,
            });
            changed = true;
        }
        if ui.button("+ Mix Shader").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MixShader { factor: 0.5 });
            changed = true;
        }
        if ui.button("+ Color Ramp").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ColorRamp {
                stops: vec![(0.0, [0.1, 0.1, 0.1, 1.0]), (1.0, [0.95, 0.95, 0.95, 1.0])],
            });
            changed = true;
        }
        if ui.button("+ Fresnel").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Fresnel { ior: 1.45 });
            changed = true;
        }
        if ui.button("+ Bump").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Bump { strength: 0.5, distance: 0.1 });
            changed = true;
        }
        if ui.button("+ Normal Map").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::NormalMap { strength: 1.0, texture_path: None });
            changed = true;
        }
        if ui.button("+ Mapping").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Mapping { offset: [0.0; 3], scale: [1.0; 3] });
            changed = true;
        }
        if ui.button("+ Image Tex").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ImageTexture { path: String::new() });
            changed = true;
        }
        if ui.button("+ Value").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Value(0.5));
            changed = true;
        }
        if ui.button("+ RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Rgb([0.85, 0.45, 0.25, 1.0]));
            changed = true;
        }

        ui.separator();

        // ── BSDF nodes (v1.138.0) ────────────────────────────────────────────
        if ui.button("+ Glass").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GlassBsdf { color: [0.9, 0.95, 1.0, 1.0], roughness: 0.05, ior: 1.52 });
            changed = true;
        }
        if ui.button("+ Transparent").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::TransparentBsdf { color: [1.0, 1.0, 1.0, 1.0] });
            changed = true;
        }
        if ui.button("+ Glossy").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GlossyBsdf { color: [0.95, 0.95, 0.95, 1.0], roughness: 0.1 });
            changed = true;
        }
        if ui.button("+ Emission").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Emission { color: [1.0, 0.95, 0.8, 1.0], strength: 1.0 });
            changed = true;
        }
        if ui.button("+ SSS").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SubsurfaceScattering { color: [0.9, 0.65, 0.5, 1.0], scale: 0.3, sharpness: 0.0 });
            changed = true;
        }
        if ui.button("+ Vol.Scatter").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VolumeScatter { color: [0.5, 0.7, 1.0, 1.0], density: 1.0, anisotropy: 0.0 });
            changed = true;
        }
        if ui.button("+ Vol.Absorb").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VolumeAbsorption { color: [0.3, 0.6, 0.9, 1.0], density: 1.0 });
            changed = true;
        }

        ui.separator();

        // ── Texture nodes (v1.138.0) ─────────────────────────────────────────
        if ui.button("+ Noise").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::NoiseTexture { scale: 5.0, detail: 4.0, roughness: 0.5, distortion: 0.0 });
            changed = true;
        }
        if ui.button("+ Voronoi").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VoronoiTexture { scale: 5.0, feature: VoronoiFeature::F1 });
            changed = true;
        }
        if ui.button("+ Wave").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::WaveTexture { scale: 5.0, distortion: 0.0, detail: 2.0, wave_type: WaveType::Bands });
            changed = true;
        }
        if ui.button("+ Checker").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CheckerTexture { color1: [0.1, 0.1, 0.1, 1.0], color2: [0.9, 0.9, 0.9, 1.0], scale: 5.0 });
            changed = true;
        }
        if ui.button("+ Gradient").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::GradientTexture { gradient_type: GradientType::Linear });
            changed = true;
        }
        if ui.button("+ Sky").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SkyTexture { sun_direction: [0.0, 1.0, 0.0], turbidity: 2.0 });
            changed = true;
        }

        ui.separator();

        // ── Utility nodes (v1.138.0) ─────────────────────────────────────────
        if ui.button("+ Math").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MathNode { operation: MathOp::Multiply, value1: 1.0, value2: 1.0, clamp_result: false });
            changed = true;
        }
        if ui.button("+ RGB→BW").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RgbToBw);
            changed = true;
        }
        if ui.button("+ Mix RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MixRgb { blend_type: MixBlendType::Mix, factor: 0.5 });
            changed = true;
        }
        if ui.button("+ RGB Curves").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RgbCurves { points: vec![(0.0, 0.0), (1.0, 1.0)] });
            changed = true;
        }
        if ui.button("+ Hue/Sat").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::HueSatValue { hue: 0.0, saturation: 1.0, value: 1.0, factor: 1.0 });
            changed = true;
        }
        if ui.button("+ AO").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::AmbientOcclusion { samples: 16, distance: 1.0 });
            changed = true;
        }
        if ui.button("+ Displace").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Displacement { scale: 0.1, midlevel: 0.5 });
            changed = true;
        }
        if ui.button("+ World").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::WorldShader { sky_top: [0.14, 0.22, 0.36], sky_horizon: [0.32, 0.36, 0.44], ambient: [0.08, 0.08, 0.10], sun_intensity: 1.0 });
            changed = true;
        }

        ui.separator();

        // ── Additional BSDF (v1.141.0) ───────────────────────────────────────
        if ui.button("+ Add Shader").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::AddShader);
            changed = true;
        }
        if ui.button("+ Translucent").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::TranslucentBsdf { color: [0.8, 0.9, 0.9, 1.0] });
            changed = true;
        }
        if ui.button("+ Refraction").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RefractionBsdf { color: [1.0; 4], roughness: 0.0, ior: 1.45 });
            changed = true;
        }
        if ui.button("+ Anisotropic").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::AnisotropicBsdf { color: [0.8, 0.8, 0.8, 1.0], roughness: 0.3, anisotropy: 0.5, rotation: 0.0 });
            changed = true;
        }
        if ui.button("+ Velvet").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VelvetBsdf { color: [0.5, 0.0, 0.1, 1.0], sigma: 1.0 });
            changed = true;
        }
        if ui.button("+ Toon").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ToonBsdf { color: [0.8, 0.8, 0.8, 1.0], size: 0.5, smooth: 0.0 });
            changed = true;
        }
        if ui.button("+ Hair").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::HairBsdf { color: [0.4, 0.3, 0.2, 1.0], roughness: 0.3, offset: 0.0 });
            changed = true;
        }
        if ui.button("+ Princ. Vol.").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::PrincipledVolume { color: [0.5, 0.5, 0.5, 1.0], density: 1.0, anisotropy: 0.0, absorption_color: [0.0, 0.0, 0.0, 1.0] });
            changed = true;
        }

        ui.separator();

        // ── Additional textures (v1.141.0) ───────────────────────────────────
        if ui.button("+ Musgrave").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MusgraveTexture { scale: 5.0, detail: 2.0, dimension: 2.0, lacunarity: 2.0 });
            changed = true;
        }
        if ui.button("+ Brick").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::BrickTexture { color1: [0.8, 0.5, 0.3, 1.0], color2: [0.9, 0.7, 0.5, 1.0], mortar: [0.9, 0.9, 0.9, 1.0], scale: 5.0, mortar_size: 0.02 });
            changed = true;
        }
        if ui.button("+ Magic").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MagicTexture { depth: 2, scale: 5.0, distortion: 1.0 });
            changed = true;
        }
        if ui.button("+ White Noise").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::WhiteNoiseTexture);
            changed = true;
        }
        if ui.button("+ Pt. Density").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::PointDensityTexture { radius: 0.3 });
            changed = true;
        }
        if ui.button("+ IES").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::IesTexture { strength: 1.0 });
            changed = true;
        }

        ui.separator();

        // ── Input / info (v1.141.0) ───────────────────────────────────────────
        if ui.button("+ Layer Wt.").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::LayerWeight { blend: 0.5 });
            changed = true;
        }
        if ui.button("+ Light Path").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::LightPath);
            changed = true;
        }
        if ui.button("+ Obj. Info").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ObjectInfo);
            changed = true;
        }
        if ui.button("+ Particle").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ParticleInfo);
            changed = true;
        }
        if ui.button("+ Camera").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CameraData);
            changed = true;
        }
        if ui.button("+ Attribute").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Attribute { name: String::new() });
            changed = true;
        }
        if ui.button("+ Tangent").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Tangent);
            changed = true;
        }

        ui.separator();

        // ── Color / utility (v1.141.0) ────────────────────────────────────────
        if ui.button("+ Bright/Co.").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::BrightContrast { bright: 0.0, contrast: 0.0 });
            changed = true;
        }
        if ui.button("+ Gamma").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Gamma { gamma: 2.2 });
            changed = true;
        }
        if ui.button("+ Invert").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::InvertColor { factor: 1.0 });
            changed = true;
        }
        if ui.button("+ Blackbody").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Blackbody);
            changed = true;
        }
        if ui.button("+ Wavelength").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Wavelength);
            changed = true;
        }
        if ui.button("+ Lt. Falloff").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::LightFalloff { strength: 1.0, smooth: 0.0 });
            changed = true;
        }

        ui.separator();

        // ── v1.147.0 — Vector nodes ──────────────────────────────────────────
        if ui.small_button("Vector Math").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VectorMath { op: graph_engine::VectorMathOp::Add });
            changed = true;
        }
        if ui.small_button("Sep XYZ").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SeparateXyz);
            changed = true;
        }
        if ui.small_button("Comb XYZ").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CombineXyz);
            changed = true;
        }
        if ui.small_button("Vec Rotate").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::VectorRotate { angle: 0.0, axis: [0.0, 0.0, 1.0] });
            changed = true;
        }
        if ui.small_button("Normal").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Normal { direction: [0.0, 0.0, 1.0] });
            changed = true;
        }

        ui.separator();

        // ── v1.147.0 — Converter nodes ───────────────────────────────────────
        if ui.small_button("Map Range").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::MapRange { from_min: 0.0, from_max: 1.0, to_min: 0.0, to_max: 1.0, clamp: true });
            changed = true;
        }
        if ui.small_button("Sep RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SeparateRgb);
            changed = true;
        }
        if ui.small_button("Comb RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CombineRgb);
            changed = true;
        }
        if ui.small_button("Sep HSV").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::SeparateHsv);
            changed = true;
        }
        if ui.small_button("Comb HSV").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::CombineHsv);
            changed = true;
        }
        if ui.small_button("Bool Math").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::BooleanMath { op: graph_engine::BooleanMathOp::And });
            changed = true;
        }
        if ui.small_button("Switch").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Switch);
            changed = true;
        }
        if ui.small_button("Clamp").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Clamp { min: 0.0, max: 1.0 });
            changed = true;
        }
        if ui.small_button("Random").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::RandomValue { seed: 0 });
            changed = true;
        }
        if ui.small_button("Shader→RGB").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::ShaderToRgb);
            changed = true;
        }

        ui.separator();

        // ── v1.147.0 — Input / special nodes ────────────────────────────────
        if ui.small_button("Geometry").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Geometry);
            changed = true;
        }
        if ui.small_button("UV Map").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::UvMap);
            changed = true;
        }
        if ui.small_button("Env Texture").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::EnvironmentTexture { path: String::new() });
            changed = true;
        }
        if ui.small_button("Holdout").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Holdout);
            changed = true;
        }
        if ui.small_button("Wireframe").clicked() {
            state.shader_node_graph.add_node(ShaderNodeKind::Wireframe);
            changed = true;
        }

        ui.separator();

        // ── Material presets ─────────────────────────────────────────────────
        egui::ComboBox::from_id_salt("mat_preset")
            .selected_text("Presets…")
            .show_ui(ui, |ui| {
                for &preset in BuiltInPreset::ALL {
                    if ui.selectable_label(false, preset.label()).clicked() {
                        state.shader_node_graph = preset.build_graph();
                        state.shader_editor_state.node_positions.clear();
                        changed = true;
                    }
                }
            });

        ui.separator();

        ui.checkbox(&mut state.shader_editor_state.auto_compile_live, "Live");
        if ui.button("Compile & Apply").clicked() {
            apply_shader_graph_to_selection(state);
            state.set_status_message("Compiled ShaderNodeGraph to active material slot");
        }
        if ui.button("Reset").clicked() {
            state.shader_node_graph = ShaderNodeGraph::new_principled("Material.001");
            state.shader_editor_state = ShaderEditorState::default();
            changed = true;
        }
    });
    changed
}
