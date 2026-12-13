//! WGSL accumulation blit shader and uniform packing for GPU path tracing.

pub(super) fn pack_blit_params(exposure: f32, bloom_intensity: f32, bloom_threshold: f32) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[0..4].copy_from_slice(&exposure.to_le_bytes());
    bytes[4..8].copy_from_slice(&bloom_intensity.to_le_bytes());
    bytes[8..12].copy_from_slice(&bloom_threshold.to_le_bytes());
    bytes
}

pub(super) const ACCUM_BLIT_WGSL: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    let p = positions[vid];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

@group(0) @binding(0)
var t_accum: texture_2d<f32>;
@group(0) @binding(1)
var<uniform> blit_params: BlitParams;

struct BlitParams {
    exposure: f32,
    bloom_intensity: f32,
    bloom_threshold: f32,
    pad: f32,
};

fn agx_tonemap(col: vec3<f32>) -> vec3<f32> {
    let agx_mat = mat3x3<f32>(
        vec3<f32>(0.84247906, 0.04232824, 0.04237565),
        vec3<f32>(0.07843360, 0.87846864, 0.07843360),
        vec3<f32>(0.07922375, 0.07916613, 0.87914297),
    );
    let agx_outset = mat3x3<f32>(
        vec3<f32>( 1.19687900, -0.05289685, -0.05297163),
        vec3<f32>(-0.09802088,  1.15190313, -0.09804345),
        vec3<f32>(-0.09902974, -0.09896118,  1.15107368),
    );
    var v = agx_mat * max(col, vec3<f32>(1e-6));
    let min_ev = -12.47393;
    let max_ev = 4.026069;
    v = clamp(log2(max(v, vec3<f32>(1e-6))), vec3<f32>(min_ev), vec3<f32>(max_ev));
    let t = (v - min_ev) / (max_ev - min_ev);
    let t2 = t * t;
    let t4 = t2 * t2;
    let s = 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2 + 0.1191 * t - 0.00232;
    let out = agx_outset * s;
    return clamp(pow(max(out, vec3<f32>(0.0)), vec3<f32>(2.2)), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn bilateral_atrous_sample(coord: vec2<i32>, dims_i: vec2<i32>) -> vec3<f32> {
    let center = textureLoad(t_accum, coord, 0).rgb;
    let c_lum = dot(center, vec3<f32>(0.2126, 0.7152, 0.0722));
    var sum = center;
    var w_sum = 1.0;

    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            if (dx == 0 && dy == 0) {
                continue;
            }
            let sc = clamp(coord + vec2<i32>(dx * 2, dy * 2), vec2<i32>(0), dims_i - vec2<i32>(1));
            let tap = textureLoad(t_accum, sc, 0).rgb;
            let t_lum = dot(tap, vec3<f32>(0.2126, 0.7152, 0.0722));
            let d = abs(t_lum - c_lum);
            let w = exp(-(d * d) / max(0.08 * (c_lum + 0.15), 0.005)) * 0.65;
            sum += tap * w;
            w_sum += w;
        }
    }
    return sum / w_sum;
}

fn sample_hdr_bloom(coord: vec2<i32>, dims_i: vec2<i32>, threshold: f32) -> vec3<f32> {
    var bloom = vec3<f32>(0.0);
    var w_sum = 0.0;
    var offsets = array<vec2<i32>, 8>(
        vec2<i32>(-4, 0), vec2<i32>(4, 0), vec2<i32>(0, -4), vec2<i32>(0, 4),
        vec2<i32>(-3, -3), vec2<i32>(3, -3), vec2<i32>(-3, 3), vec2<i32>(3, 3),
    );
    for (var i = 0u; i < 8u; i = i + 1u) {
        let sc = clamp(coord + offsets[i], vec2<i32>(0), dims_i - vec2<i32>(1));
        let col = textureLoad(t_accum, sc, 0).rgb * blit_params.exposure;
        let lum = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
        let excess = max(lum - threshold, 0.0) / max(lum, 1e-4);
        let w = select(0.55, 1.0, i < 4u);
        bloom += col * excess * w;
        w_sum += w;
    }
    return bloom / max(w_sum, 1.0);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(t_accum));
    let dims_i = vec2<i32>(dims);
    let coord = clamp(vec2<i32>(in.uv * dims), vec2<i32>(0), dims_i - vec2<i32>(1));
    let hdr = bilateral_atrous_sample(coord, dims_i) * max(blit_params.exposure, 0.01);
    let bloom = sample_hdr_bloom(coord, dims_i, blit_params.bloom_threshold);
    let combined = hdr + bloom * blit_params.bloom_intensity;
    let mapped = agx_tonemap(combined);
    var srgb = pow(mapped, vec3<f32>(1.0 / 2.2));
    // 1-LSB triangular Interleaved Gradient Noise (IGN) dithering to eliminate 8-bit banding
    let ign = fract(52.9829189 * fract(dot(vec2<f32>(coord), vec2<f32>(0.06711056, 0.00583715))));
    srgb = clamp(srgb + vec3<f32>((ign - 0.5) / 255.0), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(srgb, 1.0);
}
"#;
