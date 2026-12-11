//! All `ShaderNodeKind` variants and their parameter helper enums.

use serde::{Deserialize, Serialize};

// ─── Helper enums ─────────────────────────────────────────────────────────────

/// Math operations for the [`ShaderNodeKind::MathNode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MathOp {
    #[default]
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Log,
    Sqrt,
    Abs,
    Round,
    Floor,
    Ceil,
    Fraction,
    Modulo,
    Minimum,
    Maximum,
    Sin,
    Cos,
    Tan,
    Arcsin,
    Arccos,
    Arctan,
    Arctan2,
    Sign,
    Wrap,
}

/// Colour blend modes for [`ShaderNodeKind::MixRgb`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MixBlendType {
    #[default]
    Mix,
    Add,
    Subtract,
    Multiply,
    Screen,
    Divide,
    Difference,
    Darken,
    Lighten,
    Overlay,
    Dodge,
    Burn,
    HueBlend,
    SaturationBlend,
    ColorBlend,
    ValueBlend,
}

/// Band/ring selector for [`ShaderNodeKind::WaveTexture`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WaveType {
    #[default]
    Bands,
    Rings,
}

/// Gradient shape for [`ShaderNodeKind::GradientTexture`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GradientType {
    #[default]
    Linear,
    Quadratic,
    Easing,
    Diagonal,
    Spherical,
    Radial,
}

/// Voronoi output mode for [`ShaderNodeKind::VoronoiTexture`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VoronoiFeature {
    #[default]
    F1,
    F2,
    SmoothF1,
    Distance,
    Color,
}

// ─── Node kinds ───────────────────────────────────────────────────────────────

/// Every node type that can appear in a [`super::ShaderNodeGraph`].
///
/// **13 original nodes** + **20 new nodes** added in v1.138.0:
/// - 7 BSDF nodes: Glass, Transparent, Glossy, Emission, SSS, Volume Scatter, Volume Absorption
/// - 6 texture nodes: Noise, Voronoi, Wave, Checker, Gradient, Sky
/// - 7 utility nodes: Math, RGB to BW, Mix RGB, RGB Curves, Hue/Sat/Value, AO, Displacement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShaderNodeKind {
    // ── Original 13 ──────────────────────────────────────────────────────────
    PrincipledBsdf {
        base_color: [f32; 4],
        metallic: f32,
        roughness: f32,
        emissive: f32,
        ior: f32,
        subsurface: f32,
        coat: f32,
    },
    MixShader {
        factor: f32,
    },
    ColorRamp {
        stops: Vec<(f32, [f32; 4])>,
    },
    Mapping {
        offset: [f32; 3],
        scale: [f32; 3],
    },
    TextureCoordinate,
    ImageTexture {
        path: String,
    },
    Bump {
        strength: f32,
        distance: f32,
    },
    NormalMap {
        strength: f32,
        texture_path: Option<String>,
    },
    WorldShader {
        sky_top: [f32; 3],
        sky_horizon: [f32; 3],
        ambient: [f32; 3],
        sun_intensity: f32,
    },
    Fresnel {
        ior: f32,
    },
    Value(f32),
    Rgb([f32; 4]),
    MaterialOutput,

    // ── BSDF nodes (v1.138.0) ─────────────────────────────────────────────────
    GlassBsdf {
        color: [f32; 4],
        roughness: f32,
        ior: f32,
    },
    TransparentBsdf {
        color: [f32; 4],
    },
    GlossyBsdf {
        color: [f32; 4],
        roughness: f32,
    },
    Emission {
        color: [f32; 4],
        strength: f32,
    },
    SubsurfaceScattering {
        color: [f32; 4],
        scale: f32,
        sharpness: f32,
    },
    VolumeScatter {
        color: [f32; 4],
        density: f32,
        anisotropy: f32,
    },
    VolumeAbsorption {
        color: [f32; 4],
        density: f32,
    },

    // ── Texture nodes (v1.138.0) ─────────────────────────────────────────────
    NoiseTexture {
        scale: f32,
        detail: f32,
        roughness: f32,
        distortion: f32,
    },
    VoronoiTexture {
        scale: f32,
        feature: VoronoiFeature,
    },
    WaveTexture {
        scale: f32,
        distortion: f32,
        detail: f32,
        wave_type: WaveType,
    },
    CheckerTexture {
        color1: [f32; 4],
        color2: [f32; 4],
        scale: f32,
    },
    GradientTexture {
        gradient_type: GradientType,
    },
    SkyTexture {
        sun_direction: [f32; 3],
        turbidity: f32,
    },

    // ── Utility nodes (v1.138.0) ─────────────────────────────────────────────
    MathNode {
        operation: MathOp,
        value1: f32,
        value2: f32,
        clamp_result: bool,
    },
    RgbToBw,
    MixRgb {
        blend_type: MixBlendType,
        factor: f32,
    },
    RgbCurves {
        points: Vec<(f32, f32)>,
    },
    HueSatValue {
        hue: f32,
        saturation: f32,
        value: f32,
        factor: f32,
    },
    AmbientOcclusion {
        samples: u32,
        distance: f32,
    },
    Displacement {
        scale: f32,
        midlevel: f32,
    },

    // ── Additional BSDF nodes (v1.141.0) ─────────────────────────────────────
    AddShader,
    TranslucentBsdf {
        color: [f32; 4],
    },
    RefractionBsdf {
        color: [f32; 4],
        roughness: f32,
        ior: f32,
    },
    AnisotropicBsdf {
        color: [f32; 4],
        roughness: f32,
        anisotropy: f32,
        rotation: f32,
    },
    VelvetBsdf {
        color: [f32; 4],
        sigma: f32,
    },
    ToonBsdf {
        color: [f32; 4],
        size: f32,
        smooth: f32,
    },
    HairBsdf {
        color: [f32; 4],
        roughness: f32,
        offset: f32,
    },
    PrincipledVolume {
        color: [f32; 4],
        density: f32,
        anisotropy: f32,
        absorption_color: [f32; 4],
    },

    // ── Additional texture nodes (v1.141.0) ───────────────────────────────────
    MusgraveTexture {
        scale: f32,
        detail: f32,
        dimension: f32,
        lacunarity: f32,
    },
    BrickTexture {
        color1: [f32; 4],
        color2: [f32; 4],
        mortar: [f32; 4],
        scale: f32,
        mortar_size: f32,
    },
    MagicTexture {
        depth: u32,
        scale: f32,
        distortion: f32,
    },
    WhiteNoiseTexture,
    PointDensityTexture {
        radius: f32,
    },
    IesTexture {
        strength: f32,
    },

    // ── Input / info nodes (v1.141.0) ─────────────────────────────────────────
    LayerWeight {
        blend: f32,
    },
    LightPath,
    ObjectInfo,
    ParticleInfo,
    CameraData,
    Attribute {
        name: String,
    },
    Tangent,

    // ── Color / utility nodes (v1.141.0) ─────────────────────────────────────
    BrightContrast {
        bright: f32,
        contrast: f32,
    },
    Gamma {
        gamma: f32,
    },
    InvertColor {
        factor: f32,
    },
    Blackbody,
    Wavelength,
    LightFalloff {
        strength: f32,
        smooth: f32,
    },
    // ── v1.147.0 additions ──────────────────────────────────────────────────
    VectorMath {
        op: VectorMathOp,
    },
    SeparateXyz,
    CombineXyz,
    SeparateRgb,
    CombineRgb,
    SeparateHsv,
    CombineHsv,
    MapRange {
        from_min: f32,
        from_max: f32,
        to_min: f32,
        to_max: f32,
        clamp: bool,
    },
    BooleanMath {
        op: BooleanMathOp,
    },
    Switch,
    Geometry,
    UvMap,
    Holdout,
    EnvironmentTexture {
        path: String,
    },
    ShaderToRgb,
    RandomValue {
        seed: u32,
    },
    VectorRotate {
        angle: f32,
        axis: [f32; 3],
    },
    Normal {
        direction: [f32; 3],
    },
    Wireframe,
    Clamp {
        min: f32,
        max: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum VectorMathOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Scale,
    Normalize,
    Length,
    Dot,
    Cross,
    Reflect,
    Distance,
    Project,
    Wrap,
    Snap,
    Modulo,
    Minimum,
    Maximum,
    Absolute,
    Fraction,
    Ceil,
    Floor,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum BooleanMathOp {
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    XNor,
    Imply,
}
