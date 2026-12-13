//! WGSL compute shader definitions and dispatch helpers for GPU-accelerated
//! brush stamping, layer compositing, and Sobel normal generation.

/// WGSL compute shader for stamping a soft circular brush dab directly onto an `rgba8unorm` storage texture.
pub const BRUSH_STAMP_WGSL: &str = r#"
struct BrushParams {
    center_uv: vec2<f32>,
    radius_uv: f32,
    strength: f32,
    color: vec4<f32>,
    dims: vec2<u32>,
    _pad: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: BrushParams;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, read_write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let uv = (vec2<f32>(gid.xy) + vec2<f32>(0.5)) / vec2<f32>(params.dims);
    let dist = distance(uv, params.center_uv);
    if (dist > params.radius_uv) {
        return;
    }
    let t = clamp(1.0 - dist / max(params.radius_uv, 1e-5), 0.0, 1.0);
    let falloff = t * t * (3.0 - 2.0 * t);
    let w = clamp(falloff * params.strength, 0.0, 1.0);
    let prev = textureLoad(dst_tex, vec2<i32>(gid.xy));
    let out_col = mix(prev, params.color, w);
    textureStore(dst_tex, vec2<i32>(gid.xy), out_col);
}
"#;

/// WGSL compute shader for compositing an overlay layer texture over a base texture with a grayscale mask.
pub const LAYER_COMPOSITE_WGSL: &str = r#"
struct CompositeParams {
    opacity: f32,
    blend_mode: u32, // 0=Normal, 1=Multiply, 2=Add, 3=Screen, 4=Overlay
    has_mask: u32,
    _pad: u32,
    dims: vec2<u32>,
    _pad2: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: CompositeParams;
@group(0) @binding(1) var base_tex: texture_2d<f32>;
@group(0) @binding(2) var layer_tex: texture_2d<f32>;
@group(0) @binding(3) var mask_tex: texture_2d<f32>;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let coord = vec2<i32>(gid.xy);
    let dst = textureLoad(base_tex, coord, 0);
    let src = textureLoad(layer_tex, coord, 0);
    var m = 1.0;
    if (params.has_mask != 0u) {
        m = textureLoad(mask_tex, coord, 0).r;
    }
    let a = clamp(src.a * params.opacity * m, 0.0, 1.0);
    var blended = src.rgb;
    if (params.blend_mode == 1u) {
        blended = dst.rgb * src.rgb;
    } else if (params.blend_mode == 2u) {
        blended = min(dst.rgb + src.rgb, vec3<f32>(1.0));
    } else if (params.blend_mode == 3u) {
        blended = vec3<f32>(1.0) - (vec3<f32>(1.0) - dst.rgb) * (vec3<f32>(1.0) - src.rgb);
    } else if (params.blend_mode == 4u) {
        let low = 2.0 * dst.rgb * src.rgb;
        let high = vec3<f32>(1.0) - 2.0 * (vec3<f32>(1.0) - dst.rgb) * (vec3<f32>(1.0) - src.rgb);
        blended = select(high, low, dst.rgb < vec3<f32>(0.5));
    }
    let out_rgb = mix(dst.rgb, blended, a);
    textureStore(out_tex, coord, vec4<f32>(out_rgb, max(dst.a, a)));
}
"#;

/// WGSL compute shader for tangent-space Sobel normal generation from a height storage texture.
pub const SOBEL_NORMAL_WGSL: &str = r#"
struct SobelParams {
    strength: f32,
    _pad: f32,
    dims: vec2<u32>,
};

@group(0) @binding(0) var<uniform> params: SobelParams;
@group(0) @binding(1) var height_tex: texture_2d<f32>;
@group(0) @binding(2) var normal_out: texture_storage_2d<rgba8unorm, write>;

fn sample_h(c: vec2<i32>) -> f32 {
    let clamped = clamp(c, vec2<i32>(0), vec2<i32>(params.dims) - vec2<i32>(1));
    return textureLoad(height_tex, clamped, 0).r;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.dims.x || gid.y >= params.dims.y) {
        return;
    }
    let c = vec2<i32>(gid.xy);
    let dx = (sample_h(c + vec2<i32>(1, -1)) + 2.0 * sample_h(c + vec2<i32>(1, 0)) + sample_h(c + vec2<i32>(1, 1)))
           - (sample_h(c + vec2<i32>(-1, -1)) + 2.0 * sample_h(c + vec2<i32>(-1, 0)) + sample_h(c + vec2<i32>(-1, 1)));
    let dy = (sample_h(c + vec2<i32>(-1, 1)) + 2.0 * sample_h(c + vec2<i32>(0, 1)) + sample_h(c + vec2<i32>(1, 1)))
           - (sample_h(c + vec2<i32>(-1, -1)) + 2.0 * sample_h(c + vec2<i32>(0, -1)) + sample_h(c + vec2<i32>(1, -1)));
    let n = normalize(vec3<f32>(-dx * params.strength, -dy * params.strength, 1.0));
    textureStore(normal_out, c, vec4<f32>(n * 0.5 + vec3<f32>(0.5), 1.0));
}
"#;

/// Returns the `(label, wgsl_source)` descriptors for all 3 GPU compute kernels.
#[must_use]
pub const fn compute_kernel_sources() -> [(&'static str, &'static str); 3] {
    [
        ("brush_stamp", BRUSH_STAMP_WGSL),
        ("layer_composite", LAYER_COMPOSITE_WGSL),
        ("sobel_normal", SOBEL_NORMAL_WGSL),
    ]
}

/// Descriptor summarizing the 3 WGSL compute kernels available for `wgpu` dispatch.
#[must_use]
pub const fn compute_workgroup_size() -> [u32; 3] {
    [8, 8, 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_shaders_should_contain_entry_points() {
        assert!(BRUSH_STAMP_WGSL.contains("fn main"));
        assert!(LAYER_COMPOSITE_WGSL.contains("fn main"));
        assert!(SOBEL_NORMAL_WGSL.contains("fn main"));
        assert_eq!(compute_workgroup_size(), [8, 8, 1]);
    }
}
