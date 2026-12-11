//! Node metadata (title, sockets, header colour) for all 60 shader node types.
//! Inline parameter controls live in the `controls` submodule.

mod controls;
pub use controls::draw_node_inline_controls;

use graph_engine::ShaderNodeKind;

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
        // Additional BSDF (v1.141.0)
        ShaderNodeKind::AddShader => "Add Shader",
        ShaderNodeKind::TranslucentBsdf { .. } => "Translucent BSDF",
        ShaderNodeKind::RefractionBsdf { .. } => "Refraction BSDF",
        ShaderNodeKind::AnisotropicBsdf { .. } => "Anisotropic BSDF",
        ShaderNodeKind::VelvetBsdf { .. } => "Velvet BSDF",
        ShaderNodeKind::ToonBsdf { .. } => "Toon BSDF",
        ShaderNodeKind::HairBsdf { .. } => "Hair BSDF",
        ShaderNodeKind::PrincipledVolume { .. } => "Principled Volume",
        // Additional textures (v1.141.0)
        ShaderNodeKind::MusgraveTexture { .. } => "Musgrave Texture",
        ShaderNodeKind::BrickTexture { .. } => "Brick Texture",
        ShaderNodeKind::MagicTexture { .. } => "Magic Texture",
        ShaderNodeKind::WhiteNoiseTexture => "White Noise",
        ShaderNodeKind::PointDensityTexture { .. } => "Point Density",
        ShaderNodeKind::IesTexture { .. } => "IES Texture",
        // Input / info (v1.141.0)
        ShaderNodeKind::LayerWeight { .. } => "Layer Weight",
        ShaderNodeKind::LightPath => "Light Path",
        ShaderNodeKind::ObjectInfo => "Object Info",
        ShaderNodeKind::ParticleInfo => "Particle Info",
        ShaderNodeKind::CameraData => "Camera Data",
        ShaderNodeKind::Attribute { .. } => "Attribute",
        ShaderNodeKind::Tangent => "Tangent",
        // Color / utility (v1.141.0)
        ShaderNodeKind::BrightContrast { .. } => "Bright/Contrast",
        ShaderNodeKind::Gamma { .. } => "Gamma",
        ShaderNodeKind::InvertColor { .. } => "Invert Color",
        ShaderNodeKind::Blackbody => "Blackbody",
        ShaderNodeKind::Wavelength => "Wavelength",
        ShaderNodeKind::LightFalloff { .. } => "Light Falloff",
        ShaderNodeKind::VectorMath { .. } => "Vector Math",
        ShaderNodeKind::SeparateXyz => "Separate XYZ",
        ShaderNodeKind::CombineXyz => "Combine XYZ",
        ShaderNodeKind::SeparateRgb => "Separate RGB",
        ShaderNodeKind::CombineRgb => "Combine RGB",
        ShaderNodeKind::SeparateHsv => "Separate HSV",
        ShaderNodeKind::CombineHsv => "Combine HSV",
        ShaderNodeKind::MapRange { .. } => "Map Range",
        ShaderNodeKind::BooleanMath { .. } => "Boolean Math",
        ShaderNodeKind::Switch => "Switch",
        ShaderNodeKind::Geometry => "Geometry",
        ShaderNodeKind::UvMap => "UV Map",
        ShaderNodeKind::Holdout => "Holdout",
        ShaderNodeKind::EnvironmentTexture { .. } => "Environment Texture",
        ShaderNodeKind::ShaderToRgb => "Shader to RGB",
        ShaderNodeKind::RandomValue { .. } => "Random Value",
        ShaderNodeKind::VectorRotate { .. } => "Vector Rotate",
        ShaderNodeKind::Normal { .. } => "Normal",
        ShaderNodeKind::Wireframe => "Wireframe",
        ShaderNodeKind::Clamp { .. } => "Clamp",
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
        // Additional BSDF (v1.141.0)
        ShaderNodeKind::AddShader => (&["Shader 1", "Shader 2"], &["Shader"]),
        ShaderNodeKind::TranslucentBsdf { .. } => (&["Color"], &["BSDF"]),
        ShaderNodeKind::RefractionBsdf { .. } => (&["Color", "Roughness", "IOR"], &["BSDF"]),
        ShaderNodeKind::AnisotropicBsdf { .. } => (&["Color", "Roughness", "Anisotropy", "Tangent"], &["BSDF"]),
        ShaderNodeKind::VelvetBsdf { .. } => (&["Color", "Sigma"], &["BSDF"]),
        ShaderNodeKind::ToonBsdf { .. } => (&["Color", "Size", "Smooth"], &["BSDF"]),
        ShaderNodeKind::HairBsdf { .. } => (&["Color", "Roughness", "Offset"], &["BSDF"]),
        ShaderNodeKind::PrincipledVolume { .. } => (&["Color", "Density", "Anisotropy"], &["Volume"]),
        // Additional textures (v1.141.0)
        ShaderNodeKind::MusgraveTexture { .. } => (&["Vector", "Scale"], &["Fac"]),
        ShaderNodeKind::BrickTexture { .. } => (&["Color1", "Color2", "Mortar"], &["Color", "Fac"]),
        ShaderNodeKind::MagicTexture { .. } => (&["Vector"], &["Color", "Fac"]),
        ShaderNodeKind::WhiteNoiseTexture => (&["Vector"], &["Value", "Color"]),
        ShaderNodeKind::PointDensityTexture { .. } => (&[], &["Color", "Density"]),
        ShaderNodeKind::IesTexture { .. } => (&["Vector"], &["Fac"]),
        // Input / info (v1.141.0)
        ShaderNodeKind::LayerWeight { .. } => (&[], &["Fresnel", "Facing"]),
        ShaderNodeKind::LightPath => (&[], &["Is Camera", "Is Shadow", "Is Diffuse", "Is Glossy"]),
        ShaderNodeKind::ObjectInfo => (&[], &["Location", "Index", "Random"]),
        ShaderNodeKind::ParticleInfo => (&[], &["Index", "Age", "Lifetime", "Velocity"]),
        ShaderNodeKind::CameraData => (&[], &["View Vector", "View Z Depth"]),
        ShaderNodeKind::Attribute { .. } => (&[], &["Color", "Vector", "Fac"]),
        ShaderNodeKind::Tangent => (&[], &["Tangent"]),
        // Color / utility (v1.141.0)
        ShaderNodeKind::BrightContrast { .. } => (&["Color", "Bright", "Contrast"], &["Color"]),
        ShaderNodeKind::Gamma { .. } => (&["Color", "Gamma"], &["Color"]),
        ShaderNodeKind::InvertColor { .. } => (&["Color", "Fac"], &["Color"]),
        ShaderNodeKind::Blackbody => (&["Temperature"], &["Color"]),
        ShaderNodeKind::Wavelength => (&["Wavelength"], &["Color"]),
        ShaderNodeKind::LightFalloff { .. } => (&["Strength", "Smooth"], &["Quadratic", "Linear", "Constant"]),
        ShaderNodeKind::VectorMath { .. }  => (&["Vector", "Vector", "Scale"], &["Vector"]),
        ShaderNodeKind::SeparateXyz        => (&["Vector"], &["X", "Y", "Z"]),
        ShaderNodeKind::CombineXyz         => (&["X", "Y", "Z"], &["Vector"]),
        ShaderNodeKind::SeparateRgb        => (&["Color"], &["R", "G", "B"]),
        ShaderNodeKind::CombineRgb         => (&["R", "G", "B"], &["Color"]),
        ShaderNodeKind::SeparateHsv        => (&["Color"], &["H", "S", "V"]),
        ShaderNodeKind::CombineHsv         => (&["H", "S", "V"], &["Color"]),
        ShaderNodeKind::MapRange { .. }    => (&["Value", "From Min", "From Max", "To Min", "To Max"], &["Result"]),
        ShaderNodeKind::BooleanMath { .. } => (&["Boolean", "Boolean"], &["Boolean"]),
        ShaderNodeKind::Switch             => (&["Switch", "False", "True"], &["Output"]),
        ShaderNodeKind::Geometry           => (&[], &["Position", "Normal", "Tangent", "Backfacing", "Pointiness"]),
        ShaderNodeKind::UvMap              => (&[], &["UV"]),
        ShaderNodeKind::Holdout            => (&[], &["Holdout"]),
        ShaderNodeKind::EnvironmentTexture { .. } => (&["Vector"], &["Color"]),
        ShaderNodeKind::ShaderToRgb        => (&["Shader"], &["Color", "Alpha"]),
        ShaderNodeKind::RandomValue { .. } => (&[], &["Value"]),
        ShaderNodeKind::VectorRotate { .. } => (&["Vector", "Center", "Axis", "Angle"], &["Vector"]),
        ShaderNodeKind::Normal { .. }      => (&["Normal"], &["Normal", "Dot"]),
        ShaderNodeKind::Wireframe          => (&[], &["Fac"]),
        ShaderNodeKind::Clamp { .. }       => (&["Value", "Min", "Max"], &["Result"]),
    }
}

// ─── Header colour ────────────────────────────────────────────────────────────

#[must_use]
pub fn node_header_color(kind: &ShaderNodeKind) -> egui::Color32 {
    match kind {
        // Green — BSDF shaders
        ShaderNodeKind::PrincipledBsdf { .. }
        | ShaderNodeKind::MixShader { .. }
        | ShaderNodeKind::AddShader
        | ShaderNodeKind::GlassBsdf { .. }
        | ShaderNodeKind::TransparentBsdf { .. }
        | ShaderNodeKind::TranslucentBsdf { .. }
        | ShaderNodeKind::GlossyBsdf { .. }
        | ShaderNodeKind::RefractionBsdf { .. }
        | ShaderNodeKind::AnisotropicBsdf { .. }
        | ShaderNodeKind::VelvetBsdf { .. }
        | ShaderNodeKind::ToonBsdf { .. }
        | ShaderNodeKind::HairBsdf { .. }
        | ShaderNodeKind::SubsurfaceScattering { .. } => egui::Color32::from_rgb(48, 128, 86),
        // Orange-red — emission / volume
        ShaderNodeKind::Emission { .. }
        | ShaderNodeKind::VolumeScatter { .. }
        | ShaderNodeKind::VolumeAbsorption { .. }
        | ShaderNodeKind::PrincipledVolume { .. } => egui::Color32::from_rgb(192, 72, 50),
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
        | ShaderNodeKind::SkyTexture { .. }
        | ShaderNodeKind::MusgraveTexture { .. }
        | ShaderNodeKind::BrickTexture { .. }
        | ShaderNodeKind::MagicTexture { .. }
        | ShaderNodeKind::WhiteNoiseTexture
        | ShaderNodeKind::PointDensityTexture { .. }
        | ShaderNodeKind::IesTexture { .. } => egui::Color32::from_rgb(165, 118, 42),
        // Purple — normal / bump / displacement
        ShaderNodeKind::Bump { .. }
        | ShaderNodeKind::NormalMap { .. }
        | ShaderNodeKind::Displacement { .. }
        | ShaderNodeKind::Tangent => egui::Color32::from_rgb(92, 74, 156),
        // Teal — input / info nodes
        ShaderNodeKind::TextureCoordinate
        | ShaderNodeKind::LayerWeight { .. }
        | ShaderNodeKind::LightPath
        | ShaderNodeKind::ObjectInfo
        | ShaderNodeKind::ParticleInfo
        | ShaderNodeKind::CameraData
        | ShaderNodeKind::Attribute { .. } => egui::Color32::from_rgb(42, 102, 128),
        // Blue-grey — utility / math / color ops
        _ => egui::Color32::from_rgb(66, 98, 138),
    }
}
