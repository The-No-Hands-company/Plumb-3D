//! Per-sample evaluation and UV-space baking of a [`ShaderNodeGraph`].
//!
//! [`ShaderNodeGraph::evaluate_at`] runs the node network (ColorRamp, Mapping, ImageTexture,
//! Fresnel, Bump, NormalMap, MixShader) for one surface sample. [`ShaderNodeGraph::bake_uv_maps`]
//! evaluates it over the whole UV square so both the viewport and the path tracer can consume
//! the result through their existing albedo / normal texture paths.

use crate::shader_nodes::{BooleanMathOp, ShaderNodeGraph, ShaderNodeKind, VectorMathOp, VoronoiFeature, WaveType};
use crate::shader_noise;

const MAX_EVAL_DEPTH: usize = 16;

#[inline] fn safe_div(a: f32, b: f32) -> f32 { if b.abs() < 1e-8 { 0.0 } else { a / b } }
#[inline] fn snap1(a: f32, b: f32) -> f32 { if b.abs() < 1e-8 { 0.0 } else { (a / b).round() * b } }

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let s = if max < 1e-8 { 0.0 } else { d / max };
    let h = if d < 1e-8 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) / 6.0 }
            else if max == g { ((b - r) / d + 2.0) / 6.0 } else { ((r - g) / d + 4.0) / 6.0 };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match i % 6 { 0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t), 3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q) }
}

/// Image lookup callback: `(path, uv) -> linear RGBA`.
pub type ShaderImageSampler<'a> = &'a dyn Fn(&str, [f32; 2]) -> [f32; 4];

/// Surface point a shader graph is evaluated at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShaderEvalContext {
    pub uv: [f32; 2],
    pub world_pos: [f32; 3],
    pub normal: [f32; 3],
    /// Direction from the surface towards the viewer (zero means "facing the viewer").
    pub view_dir: [f32; 3],
}

impl ShaderEvalContext {
    /// Tangent-space bake context for UV coordinate `uv` (normal `+Z`, viewer along the normal).
    #[must_use]
    pub fn tangent_space(uv: [f32; 2]) -> Self {
        Self {
            uv,
            world_pos: [uv[0], uv[1], 0.0],
            normal: [0.0, 0.0, 1.0],
            view_dir: [0.0, 0.0, 1.0],
        }
    }
}

/// Typed value flowing through a shader socket.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderValue {
    Float(f32),
    Color([f32; 4]),
    Vector([f32; 3]),
}

impl ShaderValue {
    #[must_use]
    pub fn as_float(self) -> f32 {
        match self {
            Self::Float(f) => f,
            Self::Color(c) => (c[0] + c[1] + c[2]) / 3.0,
            Self::Vector(v) => v[0],
        }
    }

    #[must_use]
    pub fn as_color(self) -> [f32; 4] {
        match self {
            Self::Float(f) => [f, f, f, 1.0],
            Self::Color(c) => c,
            Self::Vector(v) => [v[0], v[1], v[2], 1.0],
        }
    }

    #[must_use]
    pub fn as_vector(self) -> [f32; 3] {
        match self {
            Self::Float(f) => [f, f, f],
            Self::Color(c) => [c[0], c[1], c[2]],
            Self::Vector(v) => v,
        }
    }
}

/// Result of evaluating the graph's surface output at one point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShaderSample {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: f32,
    /// Shading normal after Bump / NormalMap nodes.
    pub normal: [f32; 3],
    pub transmission: f32,
    pub ior: f32,
    pub subsurface: f32,
    pub clearcoat: f32,
}

impl Default for ShaderSample {
    fn default() -> Self {
        Self {
            base_color: [0.72, 0.73, 0.75, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            emissive: 0.0,
            normal: [0.0, 0.0, 1.0],
            transmission: 0.0,
            ior: 1.45,
            subsurface: 0.0,
            clearcoat: 0.0,
        }
    }
}

/// RGBA8 maps produced by [`ShaderNodeGraph::bake_uv_maps`].
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderBake {
    pub size: u32,
    /// sRGB-encoded base color, `size * size * 4` bytes.
    pub albedo_rgba: Vec<u8>,
    /// Tangent-space normal map (`n * 0.5 + 0.5`), `size * size * 4` bytes.
    pub normal_rgba: Vec<u8>,
    /// `true` when any texel's shading normal differs from `+Z` (Bump / NormalMap active).
    pub has_normal_detail: bool,
}

fn v3_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn v3_scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn v3_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn v3_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn v3_normalize(a: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let len = v3_dot(a, a).sqrt();
    if len < 1e-6 || !len.is_finite() {
        return fallback;
    }
    v3_scale(a, 1.0 / len)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Orthonormal `(tangent, bitangent)` basis around `normal`.
fn tangent_basis(normal: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let up = if normal[1].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let tangent = v3_normalize(v3_cross(up, normal), [1.0, 0.0, 0.0]);
    let bitangent = v3_cross(normal, tangent);
    (tangent, bitangent)
}

fn linear_to_srgb_byte(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5) as u8
}

impl ShaderNodeGraph {
    /// Evaluates the graph's `MaterialOutput` at `ctx`.
    #[must_use]
    pub fn evaluate_at(
        &self,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
    ) -> ShaderSample {
        let fallback = Self::default_sample(ctx);
        let Some(out) = self.output_node else {
            return fallback;
        };
        self.eval_sample(out, ctx, sampler, 0)
    }

    /// Returns `true` when a procedural node feeds the surface so the result cannot be expressed
    /// as flat PBR constants (triggers UV bake path).
    #[must_use]
    pub fn is_procedural(&self) -> bool {
        self.links.iter().any(|l| {
            matches!(
                self.nodes.get(l.from_node),
                Some(
                    ShaderNodeKind::ColorRamp { .. }
                        | ShaderNodeKind::Mapping { .. }
                        | ShaderNodeKind::TextureCoordinate
                        | ShaderNodeKind::ImageTexture { .. }
                        | ShaderNodeKind::Bump { .. }
                        | ShaderNodeKind::NormalMap { .. }
                        | ShaderNodeKind::Fresnel { .. }
                        | ShaderNodeKind::NoiseTexture { .. }
                        | ShaderNodeKind::VoronoiTexture { .. }
                        | ShaderNodeKind::WaveTexture { .. }
                        | ShaderNodeKind::CheckerTexture { .. }
                        | ShaderNodeKind::GradientTexture { .. }
                        | ShaderNodeKind::SkyTexture { .. }
                        | ShaderNodeKind::MathNode { .. }
                        | ShaderNodeKind::RgbToBw
                        | ShaderNodeKind::MixRgb { .. }
                        | ShaderNodeKind::RgbCurves { .. }
                        | ShaderNodeKind::HueSatValue { .. }
                        | ShaderNodeKind::Displacement { .. }
                )
            )
        })
    }

    /// Bakes base color and tangent-space normal over the full UV square.
    ///
    /// Returns `None` when `size` is `0` or larger than 4096.
    #[must_use]
    pub fn bake_uv_maps(
        &self,
        size: u32,
        sampler: ShaderImageSampler<'_>,
    ) -> Option<ShaderBake> {
        if size == 0 || size > 4096 {
            return None;
        }
        let texels = (size as usize) * (size as usize);
        let mut albedo_rgba = Vec::with_capacity(texels * 4);
        let mut normal_rgba = Vec::with_capacity(texels * 4);
        let mut has_normal_detail = false;
        let inv = 1.0 / size as f32;
        for y in 0..size {
            for x in 0..size {
                // Image row 0 is the top, matching the viewer's `v = 1 - y` convention.
                let uv = [(x as f32 + 0.5) * inv, 1.0 - (y as f32 + 0.5) * inv];
                let s = self.evaluate_at(&ShaderEvalContext::tangent_space(uv), sampler);
                for c in &s.base_color[..3] {
                    albedo_rgba.push(linear_to_srgb_byte(*c));
                }
                albedo_rgba.push((s.base_color[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                if (s.normal[0].abs() + s.normal[1].abs()) > 1e-3 {
                    has_normal_detail = true;
                }
                for c in &s.normal {
                    normal_rgba.push(((c * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                }
                normal_rgba.push(255);
            }
        }
        Some(ShaderBake {
            size,
            albedo_rgba,
            normal_rgba,
            has_normal_detail,
        })
    }

    fn default_sample(ctx: &ShaderEvalContext) -> ShaderSample {
        ShaderSample { normal: ctx.normal, ..ShaderSample::default() }
    }

    fn eval_input(
        &self,
        node: usize,
        socket: usize,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
        depth: usize,
    ) -> Option<ShaderValue> {
        let src = self.upstream_node(node, socket)?;
        self.eval_value(src, ctx, sampler, depth + 1)
    }

    fn eval_value(
        &self,
        node: usize,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
        depth: usize,
    ) -> Option<ShaderValue> {
        if depth > MAX_EVAL_DEPTH {
            return None;
        }
        let uv_vec = [ctx.uv[0], ctx.uv[1], 0.0];
        match self.nodes.get(node)? {
            ShaderNodeKind::Value(v) => Some(ShaderValue::Float(*v)),
            ShaderNodeKind::Rgb(c) => Some(ShaderValue::Color(*c)),
            ShaderNodeKind::TextureCoordinate => Some(ShaderValue::Vector(uv_vec)),
            ShaderNodeKind::Fresnel { ior } => {
                let n = v3_normalize(ctx.normal, [0.0, 0.0, 1.0]);
                let ndv = v3_dot(n, v3_normalize(ctx.view_dir, n)).abs().clamp(0.0, 1.0);
                let r0 = ((ior - 1.0) / (ior + 1.0)).powi(2);
                Some(ShaderValue::Float(r0 + (1.0 - r0) * (1.0 - ndv).powi(5)))
            }
            ShaderNodeKind::Mapping { offset, scale } => {
                let v = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(uv_vec, ShaderValue::as_vector);
                Some(ShaderValue::Vector([
                    v[0] * scale[0] + offset[0],
                    v[1] * scale[1] + offset[1],
                    v[2] * scale[2] + offset[2],
                ]))
            }
            ShaderNodeKind::ImageTexture { path } => {
                if path.is_empty() {
                    return Some(ShaderValue::Color([0.8, 0.8, 0.8, 1.0]));
                }
                let v = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(uv_vec, ShaderValue::as_vector);
                Some(ShaderValue::Color(sampler(path, [v[0], v[1]])))
            }
            ShaderNodeKind::ColorRamp { stops } => {
                let fac = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(0.5, ShaderValue::as_float)
                    .clamp(0.0, 1.0);
                Some(ShaderValue::Color(sample_ramp(stops, fac)))
            }
            ShaderNodeKind::Bump { strength, distance } => {
                Some(ShaderValue::Vector(self.eval_bump(
                    node, *strength, *distance, ctx, sampler, depth,
                )))
            }
            ShaderNodeKind::NormalMap {
                strength,
                texture_path,
            } => Some(ShaderValue::Vector(self.eval_normal_map(
                node,
                *strength,
                texture_path.as_deref(),
                ctx,
                sampler,
                depth,
            ))),
            // ── Texture nodes (v1.138.0) ─────────────────────────────────────
            ShaderNodeKind::NoiseTexture { scale, detail, roughness, distortion } => {
                let uv = ctx.uv;
                let d = shader_noise::fbm(uv[0] * scale + 1.7, uv[1] * scale + 9.2, 2, 0.5)
                    * distortion;
                let n = shader_noise::fbm(
                    (uv[0] + d) * scale,
                    (uv[1] + d) * scale,
                    (*detail as usize).clamp(1, 8),
                    *roughness,
                );
                Some(ShaderValue::Color([n, n, n, 1.0]))
            }
            ShaderNodeKind::VoronoiTexture { scale, feature } => {
                let (x, y) = (ctx.uv[0] * scale, ctx.uv[1] * scale);
                match feature {
                    VoronoiFeature::Color => {
                        Some(ShaderValue::Color(shader_noise::voronoi_color(x, y)))
                    }
                    _ => Some(ShaderValue::Float(shader_noise::voronoi_f1(x, y))),
                }
            }
            ShaderNodeKind::WaveTexture { scale, distortion, detail, wave_type } => {
                let (x, y) = (ctx.uv[0], ctx.uv[1]);
                let v = match wave_type {
                    WaveType::Bands => {
                        shader_noise::wave_bands(x, y, *scale, *distortion, *detail)
                    }
                    WaveType::Rings => shader_noise::wave_rings(x, y, *scale, *distortion),
                };
                Some(ShaderValue::Float(v))
            }
            ShaderNodeKind::CheckerTexture { color1, color2, scale } => {
                let f = shader_noise::checker2d(ctx.uv[0], ctx.uv[1], *scale);
                let c1 = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color1, ShaderValue::as_color);
                let c2 = self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*color2, ShaderValue::as_color);
                Some(ShaderValue::Color(if f < 0.5 { c1 } else { c2 }))
            }
            ShaderNodeKind::GradientTexture { gradient_type } => Some(ShaderValue::Float(
                shader_noise::eval_gradient(*gradient_type, ctx.uv),
            )),
            ShaderNodeKind::SkyTexture { sun_direction, turbidity } => Some(ShaderValue::Color(
                shader_noise::sky_color(*sun_direction, ctx.view_dir[1], *turbidity),
            )),
            // ── Utility nodes (v1.138.0) ─────────────────────────────────────
            ShaderNodeKind::MathNode { operation, value1, value2, clamp_result } => {
                let a = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*value1, ShaderValue::as_float);
                let b = self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*value2, ShaderValue::as_float);
                let v = shader_noise::apply_math_op(*operation, a, b);
                Some(ShaderValue::Float(if *clamp_result { v.clamp(0.0, 1.0) } else { v }))
            }
            ShaderNodeKind::RgbToBw => {
                let c = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or([0.5, 0.5, 0.5, 1.0], ShaderValue::as_color);
                Some(ShaderValue::Float(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]))
            }
            ShaderNodeKind::MixRgb { blend_type, factor } => {
                let f = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*factor, ShaderValue::as_float)
                    .clamp(0.0, 1.0);
                let a = self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or([0.0; 4], ShaderValue::as_color);
                let b = self
                    .eval_input(node, 2, ctx, sampler, depth)
                    .map_or([1.0, 1.0, 1.0, 1.0], ShaderValue::as_color);
                Some(ShaderValue::Color(shader_noise::apply_mix_blend(*blend_type, a, b, f)))
            }
            ShaderNodeKind::RgbCurves { points } => {
                let c = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or([0.5, 0.5, 0.5, 1.0], ShaderValue::as_color);
                Some(ShaderValue::Color(shader_noise::rgb_curves_apply(points, c)))
            }
            ShaderNodeKind::HueSatValue { hue, saturation, value, factor } => {
                let col = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or([0.5, 0.5, 0.5, 1.0], ShaderValue::as_color);
                let f = self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*factor, ShaderValue::as_float)
                    .clamp(0.0, 1.0);
                let hsv = shader_noise::rgb_to_hsv([col[0], col[1], col[2]]);
                let new_hsv = [
                    (hsv[0] + hue).rem_euclid(1.0),
                    (hsv[1] * saturation).clamp(0.0, 1.0),
                    (hsv[2] * value).clamp(0.0, 1.0),
                ];
                let rgb = shader_noise::hsv_to_rgb(new_hsv);
                Some(ShaderValue::Color([
                    lerp(col[0], rgb[0], f),
                    lerp(col[1], rgb[1], f),
                    lerp(col[2], rgb[2], f),
                    col[3],
                ]))
            }
            ShaderNodeKind::AmbientOcclusion { .. } => {
                // Real AO requires scene geometry; return fully unoccluded in CPU eval.
                Some(ShaderValue::Float(1.0))
            }
            ShaderNodeKind::Displacement { scale, midlevel } => {
                let h = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(0.5, ShaderValue::as_float);
                let d = (h - midlevel) * scale;
                Some(ShaderValue::Vector([
                    ctx.normal[0] * d,
                    ctx.normal[1] * d,
                    ctx.normal[2] * d,
                ]))
            }
            // ── v1.147.0 nodes ───────────────────────────────────────────────
            ShaderNodeKind::VectorMath { op } => {
                let a = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 3], ShaderValue::as_vector);
                let b = self.eval_input(node, 1, ctx, sampler, depth).map_or([0.0_f32; 3], ShaderValue::as_vector);
                let scale = self.eval_input(node, 2, ctx, sampler, depth).map_or(1.0, ShaderValue::as_float);
                Some(match op {
                    VectorMathOp::Add      => ShaderValue::Vector([a[0]+b[0], a[1]+b[1], a[2]+b[2]]),
                    VectorMathOp::Subtract => ShaderValue::Vector([a[0]-b[0], a[1]-b[1], a[2]-b[2]]),
                    VectorMathOp::Multiply => ShaderValue::Vector([a[0]*b[0], a[1]*b[1], a[2]*b[2]]),
                    VectorMathOp::Divide   => ShaderValue::Vector([safe_div(a[0],b[0]), safe_div(a[1],b[1]), safe_div(a[2],b[2])]),
                    VectorMathOp::Scale    => ShaderValue::Vector([a[0]*scale, a[1]*scale, a[2]*scale]),
                    VectorMathOp::Normalize => { let len = (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt().max(1e-8); ShaderValue::Vector([a[0]/len, a[1]/len, a[2]/len]) }
                    VectorMathOp::Length   => ShaderValue::Float((a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt()),
                    VectorMathOp::Dot      => ShaderValue::Float(a[0]*b[0]+a[1]*b[1]+a[2]*b[2]),
                    VectorMathOp::Cross    => ShaderValue::Vector([a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]),
                    VectorMathOp::Distance => { let d = [a[0]-b[0], a[1]-b[1], a[2]-b[2]]; ShaderValue::Float((d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()) }
                    VectorMathOp::Reflect  => { let dn = a[0]*b[0]+a[1]*b[1]+a[2]*b[2]; ShaderValue::Vector([a[0]-2.0*dn*b[0], a[1]-2.0*dn*b[1], a[2]-2.0*dn*b[2]]) }
                    VectorMathOp::Project  => { let dn = (a[0]*b[0]+a[1]*b[1]+a[2]*b[2]).max(1e-8); let bb = (b[0]*b[0]+b[1]*b[1]+b[2]*b[2]).max(1e-8); let s = dn/bb; ShaderValue::Vector([b[0]*s, b[1]*s, b[2]*s]) }
                    VectorMathOp::Wrap     => ShaderValue::Vector([a[0].rem_euclid(b[0].max(1e-8)), a[1].rem_euclid(b[1].max(1e-8)), a[2].rem_euclid(b[2].max(1e-8))]),
                    VectorMathOp::Snap     => ShaderValue::Vector([snap1(a[0],b[0]), snap1(a[1],b[1]), snap1(a[2],b[2])]),
                    VectorMathOp::Modulo   => ShaderValue::Vector([a[0]%b[0].max(1e-8), a[1]%b[1].max(1e-8), a[2]%b[2].max(1e-8)]),
                    VectorMathOp::Minimum  => ShaderValue::Vector([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]),
                    VectorMathOp::Maximum  => ShaderValue::Vector([a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]),
                    VectorMathOp::Absolute => ShaderValue::Vector([a[0].abs(), a[1].abs(), a[2].abs()]),
                    VectorMathOp::Fraction => ShaderValue::Vector([a[0].fract(), a[1].fract(), a[2].fract()]),
                    VectorMathOp::Ceil     => ShaderValue::Vector([a[0].ceil(), a[1].ceil(), a[2].ceil()]),
                    VectorMathOp::Floor    => ShaderValue::Vector([a[0].floor(), a[1].floor(), a[2].floor()]),
                })
            }
            ShaderNodeKind::SeparateXyz => {
                let v = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 3], ShaderValue::as_vector);
                Some(ShaderValue::Vector(v))
            }
            ShaderNodeKind::CombineXyz => {
                let x = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let y = self.eval_input(node, 1, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let z = self.eval_input(node, 2, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                Some(ShaderValue::Vector([x, y, z]))
            }
            ShaderNodeKind::SeparateRgb => {
                let c = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 4], ShaderValue::as_color);
                Some(ShaderValue::Vector([c[0], c[1], c[2]]))
            }
            ShaderNodeKind::CombineRgb => {
                let r = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let g = self.eval_input(node, 1, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let b = self.eval_input(node, 2, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                Some(ShaderValue::Color([r, g, b, 1.0]))
            }
            ShaderNodeKind::SeparateHsv => {
                let c = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 4], ShaderValue::as_color);
                let (h, s, v) = rgb_to_hsv(c[0], c[1], c[2]);
                Some(ShaderValue::Vector([h, s, v]))
            }
            ShaderNodeKind::CombineHsv => {
                let h = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let s = self.eval_input(node, 1, ctx, sampler, depth).map_or(1.0, ShaderValue::as_float);
                let v2 = self.eval_input(node, 2, ctx, sampler, depth).map_or(1.0, ShaderValue::as_float);
                let (r, g, b) = hsv_to_rgb(h, s, v2);
                Some(ShaderValue::Color([r, g, b, 1.0]))
            }
            ShaderNodeKind::MapRange { from_min, from_max, to_min, to_max, clamp } => {
                let v = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                let range = from_max - from_min;
                let t = if range.abs() < 1e-8 { 0.0 } else { (v - from_min) / range };
                let t = if *clamp { t.clamp(0.0, 1.0) } else { t };
                Some(ShaderValue::Float(to_min + t * (to_max - to_min)))
            }
            ShaderNodeKind::BooleanMath { op } => {
                let a = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float) >= 0.5;
                let b = self.eval_input(node, 1, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float) >= 0.5;
                let result = match op {
                    BooleanMathOp::And   => a && b,
                    BooleanMathOp::Or    => a || b,
                    BooleanMathOp::Not   => !a,
                    BooleanMathOp::Nand  => !(a && b),
                    BooleanMathOp::Nor   => !(a || b),
                    BooleanMathOp::Xor   => a ^ b,
                    BooleanMathOp::XNor  => !(a ^ b),
                    BooleanMathOp::Imply => !a || b,
                };
                Some(ShaderValue::Float(if result { 1.0 } else { 0.0 }))
            }
            ShaderNodeKind::Switch => {
                let sw = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float) >= 0.5;
                if sw { self.eval_input(node, 2, ctx, sampler, depth) } else { self.eval_input(node, 1, ctx, sampler, depth) }
            }
            ShaderNodeKind::Geometry => Some(ShaderValue::Vector(ctx.normal)),
            ShaderNodeKind::UvMap => Some(ShaderValue::Vector([ctx.uv[0], ctx.uv[1], 0.0])),
            ShaderNodeKind::Holdout => Some(ShaderValue::Color([0.0, 0.0, 0.0, 0.0])),
            ShaderNodeKind::EnvironmentTexture { .. } => Some(ShaderValue::Color([0.5, 0.5, 0.5, 1.0])),
            ShaderNodeKind::ShaderToRgb => {
                let c = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 4], ShaderValue::as_color);
                Some(ShaderValue::Color(c))
            }
            ShaderNodeKind::RandomValue { seed } => {
                let h = (*seed as f32 * 0.618_033_9 + ctx.uv[0] * 127.1 + ctx.uv[1] * 311.7).sin().abs();
                Some(ShaderValue::Float(h.fract()))
            }
            ShaderNodeKind::VectorRotate { angle, axis } => {
                let v = self.eval_input(node, 0, ctx, sampler, depth).map_or([0.0_f32; 3], ShaderValue::as_vector);
                let ax = { let len = (axis[0]*axis[0]+axis[1]*axis[1]+axis[2]*axis[2]).sqrt().max(1e-8); [axis[0]/len, axis[1]/len, axis[2]/len] };
                let (s, c) = (angle.sin(), angle.cos());
                let dot = v[0]*ax[0]+v[1]*ax[1]+v[2]*ax[2];
                let cross = [ax[1]*v[2]-ax[2]*v[1], ax[2]*v[0]-ax[0]*v[2], ax[0]*v[1]-ax[1]*v[0]];
                Some(ShaderValue::Vector([
                    v[0]*c + cross[0]*s + ax[0]*dot*(1.0-c),
                    v[1]*c + cross[1]*s + ax[1]*dot*(1.0-c),
                    v[2]*c + cross[2]*s + ax[2]*dot*(1.0-c),
                ]))
            }
            ShaderNodeKind::Normal { direction } => Some(ShaderValue::Vector(*direction)),
            ShaderNodeKind::Wireframe => Some(ShaderValue::Float(0.0)),
            ShaderNodeKind::Clamp { min, max } => {
                let v = self.eval_input(node, 0, ctx, sampler, depth).map_or(0.0, ShaderValue::as_float);
                Some(ShaderValue::Float(v.clamp(*min, *max)))
            }
            _ => None,
        }
    }

    fn eval_bump(
        &self,
        node: usize,
        strength: f32,
        distance: f32,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
        depth: usize,
    ) -> [f32; 3] {
        let n = v3_normalize(ctx.normal, [0.0, 0.0, 1.0]);
        let height_at = |uv: [f32; 2]| -> Option<f32> {
            let shifted = ShaderEvalContext { uv, ..*ctx };
            self.eval_input(node, 0, &shifted, sampler, depth)
                .map(ShaderValue::as_float)
        };
        const EPS: f32 = 1.0 / 512.0;
        let (Some(h0), Some(hu), Some(hv)) = (
            height_at(ctx.uv),
            height_at([ctx.uv[0] + EPS, ctx.uv[1]]),
            height_at([ctx.uv[0], ctx.uv[1] + EPS]),
        ) else {
            return n;
        };
        let k = strength * distance * 10.0;
        let dh_du = (hu - h0) / EPS;
        let dh_dv = (hv - h0) / EPS;
        let (t, b) = tangent_basis(n);
        let offset = v3_add(v3_scale(t, dh_du * k * EPS), v3_scale(b, dh_dv * k * EPS));
        v3_normalize([n[0] - offset[0], n[1] - offset[1], n[2] - offset[2]], n)
    }

    fn eval_normal_map(
        &self,
        node: usize,
        strength: f32,
        texture_path: Option<&str>,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
        depth: usize,
    ) -> [f32; 3] {
        let n = v3_normalize(ctx.normal, [0.0, 0.0, 1.0]);
        let color = if let Some(v) = self.eval_input(node, 0, ctx, sampler, depth) {
            v.as_color()
        } else if let Some(path) = texture_path.filter(|p| !p.is_empty()) {
            sampler(path, ctx.uv)
        } else {
            return n;
        };
        let ts = [
            (color[0] * 2.0 - 1.0) * strength,
            (color[1] * 2.0 - 1.0) * strength,
            color[2] * 2.0 - 1.0,
        ];
        let (t, b) = tangent_basis(n);
        let world = v3_add(
            v3_add(v3_scale(t, ts[0]), v3_scale(b, ts[1])),
            v3_scale(n, ts[2]),
        );
        v3_normalize(world, n)
    }

    fn eval_sample(
        &self,
        node: usize,
        ctx: &ShaderEvalContext,
        sampler: ShaderImageSampler<'_>,
        depth: usize,
    ) -> ShaderSample {
        let fallback = Self::default_sample(ctx);
        if depth > MAX_EVAL_DEPTH {
            return fallback;
        }
        let Some(kind) = self.nodes.get(node) else {
            return fallback;
        };
        match kind {
            ShaderNodeKind::MaterialOutput => self
                .upstream_node(node, 0)
                .map_or(fallback, |src| self.eval_sample(src, ctx, sampler, depth + 1)),
            ShaderNodeKind::PrincipledBsdf {
                base_color,
                metallic,
                roughness,
                emissive,
                ior,
                subsurface,
                coat,
            } => ShaderSample {
                base_color: self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*base_color, ShaderValue::as_color),
                metallic: self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*metallic, ShaderValue::as_float)
                    .clamp(0.0, 1.0),
                roughness: self
                    .eval_input(node, 2, ctx, sampler, depth)
                    .map_or(*roughness, ShaderValue::as_float)
                    .clamp(0.0, 1.0),
                emissive: *emissive,
                normal: self
                    .eval_input(node, 3, ctx, sampler, depth)
                    .map_or(ctx.normal, ShaderValue::as_vector),
                ior: *ior,
                subsurface: *subsurface,
                clearcoat: *coat,
                ..Self::default_sample(ctx)
            },
            ShaderNodeKind::MixShader { factor } => {
                let f = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*factor, ShaderValue::as_float)
                    .clamp(0.0, 1.0);
                let a = self
                    .upstream_node(node, 1)
                    .map_or(fallback, |s| self.eval_sample(s, ctx, sampler, depth + 1));
                let b = self
                    .upstream_node(node, 2)
                    .map_or(fallback, |s| self.eval_sample(s, ctx, sampler, depth + 1));
                let mut color = [0.0; 4];
                for (i, c) in color.iter_mut().enumerate() {
                    *c = lerp(a.base_color[i], b.base_color[i], f);
                }
                let blended_normal = [
                    lerp(a.normal[0], b.normal[0], f),
                    lerp(a.normal[1], b.normal[1], f),
                    lerp(a.normal[2], b.normal[2], f),
                ];
                ShaderSample {
                    base_color: color,
                    metallic: lerp(a.metallic, b.metallic, f),
                    roughness: lerp(a.roughness, b.roughness, f),
                    emissive: lerp(a.emissive, b.emissive, f),
                    normal: v3_normalize(blended_normal, ctx.normal),
                    transmission: lerp(a.transmission, b.transmission, f),
                    ior: lerp(a.ior, b.ior, f),
                    subsurface: lerp(a.subsurface, b.subsurface, f),
                    clearcoat: lerp(a.clearcoat, b.clearcoat, f),
                }
            }
            // ── BSDF nodes (v1.138.0) ─────────────────────────────────────────
            ShaderNodeKind::GlassBsdf { color, roughness, ior } => ShaderSample {
                base_color: self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color),
                metallic: 0.05,
                roughness: self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*roughness, ShaderValue::as_float)
                    .clamp(0.0, 1.0),
                transmission: 1.0,
                ior: *ior,
                ..Self::default_sample(ctx)
            },
            ShaderNodeKind::TransparentBsdf { color } => {
                let col = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color);
                ShaderSample {
                    base_color: [col[0], col[1], col[2], 0.0],
                    transmission: 1.0,
                    ior: 1.0,
                    ..Self::default_sample(ctx)
                }
            }
            ShaderNodeKind::GlossyBsdf { color, roughness } => ShaderSample {
                base_color: self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color),
                metallic: 1.0,
                roughness: self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*roughness, ShaderValue::as_float)
                    .clamp(0.0, 1.0),
                ..Self::default_sample(ctx)
            },
            ShaderNodeKind::Emission { color, strength } => ShaderSample {
                base_color: self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color),
                emissive: self
                    .eval_input(node, 1, ctx, sampler, depth)
                    .map_or(*strength, ShaderValue::as_float)
                    .max(0.0),
                metallic: 0.0,
                roughness: 1.0,
                ..Self::default_sample(ctx)
            },
            ShaderNodeKind::SubsurfaceScattering { color, scale, .. } => ShaderSample {
                base_color: self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color),
                subsurface: scale.clamp(0.0, 1.0),
                roughness: (1.0 - scale.clamp(0.0, 1.0) * 0.5).clamp(0.0, 1.0),
                ..Self::default_sample(ctx)
            },
            ShaderNodeKind::VolumeScatter { color, density, .. } => {
                let col = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color);
                ShaderSample {
                    base_color: [col[0], col[1], col[2], density.clamp(0.0, 1.0)],
                    roughness: 0.8,
                    ..Self::default_sample(ctx)
                }
            }
            ShaderNodeKind::VolumeAbsorption { color, density } => {
                let col = self
                    .eval_input(node, 0, ctx, sampler, depth)
                    .map_or(*color, ShaderValue::as_color);
                ShaderSample {
                    base_color: [col[0], col[1], col[2], density.clamp(0.0, 1.0)],
                    roughness: 0.8,
                    ..Self::default_sample(ctx)
                }
            }
            _ => fallback,
        }
    }
}

fn sample_ramp(stops: &[(f32, [f32; 4])], fac: f32) -> [f32; 4] {
    let Some(first) = stops.first() else {
        return [fac, fac, fac, 1.0];
    };
    if fac <= first.0 {
        return first.1;
    }
    for win in stops.windows(2) {
        let (t0, c0) = win[0];
        let (t1, c1) = win[1];
        if fac <= t1 {
            let f = ((fac - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
            return [
                lerp(c0[0], c1[0], f),
                lerp(c0[1], c1[1], f),
                lerp(c0[2], c1[2], f),
                lerp(c0[3], c1[3], f),
            ];
        }
    }
    stops[stops.len() - 1].1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_images(_: &str, _: [f32; 2]) -> [f32; 4] {
        [0.5, 0.5, 1.0, 1.0]
    }

    fn graph_with_ramp_from_u() -> ShaderNodeGraph {
        let mut g = ShaderNodeGraph::new_principled("Ramp");
        let coord = g.add_node(ShaderNodeKind::TextureCoordinate);
        let ramp = g.add_node(ShaderNodeKind::ColorRamp {
            stops: vec![(0.0, [0.0, 0.0, 0.0, 1.0]), (1.0, [1.0, 1.0, 1.0, 1.0])],
        });
        g.link(coord, 0, ramp, 0);
        g.link(ramp, 0, 0, 0);
        g
    }

    #[test]
    fn test_evaluate_at_when_ramp_driven_by_uv_should_vary_across_u() {
        let g = graph_with_ramp_from_u();
        let lo = g.evaluate_at(&ShaderEvalContext::tangent_space([0.1, 0.5]), &no_images);
        let hi = g.evaluate_at(&ShaderEvalContext::tangent_space([0.9, 0.5]), &no_images);
        assert!(hi.base_color[0] > lo.base_color[0] + 0.5);
        assert!(g.is_procedural());
    }

    #[test]
    fn test_bake_uv_maps_when_ramp_graph_should_produce_gradient_albedo() {
        let g = graph_with_ramp_from_u();
        let bake = g.bake_uv_maps(8, &no_images).expect("bake");
        assert_eq!(bake.albedo_rgba.len(), 8 * 8 * 4);
        let left = bake.albedo_rgba[0];
        let right = bake.albedo_rgba[7 * 4];
        assert!(right > left);
        assert!(!bake.has_normal_detail);
    }

    #[test]
    fn test_evaluate_at_when_bump_height_ramps_should_tilt_normal() {
        let mut g = ShaderNodeGraph::new_principled("Bump");
        let coord = g.add_node(ShaderNodeKind::TextureCoordinate);
        let bump = g.add_node(ShaderNodeKind::Bump {
            strength: 1.0,
            distance: 1.0,
        });
        g.link(coord, 0, bump, 0);
        g.link(bump, 0, 0, 3);
        let s = g.evaluate_at(&ShaderEvalContext::tangent_space([0.5, 0.5]), &no_images);
        assert!(s.normal[0].abs() > 1e-3, "normal must tilt along U: {:?}", s.normal);
        assert!((v3_dot(s.normal, s.normal) - 1.0).abs() < 1e-3);
        let bake = g.bake_uv_maps(4, &no_images).expect("bake");
        assert!(bake.has_normal_detail);
    }

    #[test]
    fn test_bake_uv_maps_when_size_invalid_should_return_none() {
        let g = ShaderNodeGraph::new_principled("x");
        assert!(g.bake_uv_maps(0, &no_images).is_none());
        assert!(g.bake_uv_maps(5000, &no_images).is_none());
    }

    #[test]
    fn test_evaluate_at_when_fresnel_viewed_at_grazing_angle_should_exceed_normal_incidence() {
        let mut g = ShaderNodeGraph::new_principled("Fresnel");
        let f = g.add_node(ShaderNodeKind::Fresnel { ior: 1.45 });
        g.link(f, 0, 0, 1);
        let head_on = ShaderEvalContext::tangent_space([0.5, 0.5]);
        let grazing = ShaderEvalContext {
            view_dir: [1.0, 0.0, 0.05],
            ..head_on
        };
        let a = g.evaluate_at(&head_on, &no_images).metallic;
        let b = g.evaluate_at(&grazing, &no_images).metallic;
        assert!(b > a);
    }
}
