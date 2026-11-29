// 3D Gaussian Splatting Billboard Rasterizer Shader
// Evaluates 2D projective Jacobian, EWA covariance matrix, and anisotropic Gaussian exponential falloff.

pub const GAUSSIAN_SPLAT_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};

struct GaussianParams {
    viewport_size: vec2<f32>,
    focal_length: vec2<f32>,
    splat_scale: f32,
    opacity_scale: f32,
    pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> splat_params: GaussianParams;

struct VertexInput {
    @location(0) quad_pos: vec2<f32>,
    @location(1) position_opacity: vec4<f32>,
    @location(2) color_scale: vec4<f32>,
    @location(3) cov3d_0: vec4<f32>,
    @location(4) cov3d_1: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) delta_pixels: vec2<f32>,
    @location(1) conic: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) opacity: f32,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let center = in.position_opacity.xyz;
    let base_opacity = in.position_opacity.w * splat_params.opacity_scale;
    let color = in.color_scale.rgb;
    let scale_mult = in.color_scale.w * splat_params.splat_scale;

    let p_clip = camera.view_proj * vec4<f32>(center, 1.0);

    if (p_clip.w <= 0.05) {
        out.clip_position = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        out.opacity = 0.0;
        return out;
    }

    let depth = p_clip.w;
    let inv_depth = 1.0 / depth;

    let s2 = scale_mult * scale_mult;
    let cxx = in.cov3d_0.x * s2;
    let cxy = in.cov3d_0.y * s2;
    let cxz = in.cov3d_0.z * s2;
    let cyy = in.cov3d_1.x * s2;
    let cyz = in.cov3d_1.y * s2;
    let czz = in.cov3d_1.z * s2;

    let fx = splat_params.focal_length.x;
    let fy = splat_params.focal_length.y;
    let jx = fx * inv_depth;
    let jy = fy * inv_depth;

    let v_xx = jx * jx * cxx + 0.3;
    let v_xy = jx * jy * cxy;
    let v_yy = jy * jy * cyy + 0.3;

    let det = v_xx * v_yy - v_xy * v_xy;
    if (det <= 0.0001) {
        out.clip_position = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        out.opacity = 0.0;
        return out;
    }

    let inv_det = 1.0 / det;
    let conic = vec3<f32>(v_yy * inv_det, -v_xy * inv_det, v_xx * inv_det);

    let mid = 0.5 * (v_xx + v_yy);
    let disc = sqrt(max(0.1, 0.25 * (v_xx - v_yy) * (v_xx - v_yy) + v_xy * v_xy));
    let lambda1 = mid + disc;
    let lambda2 = max(0.1, mid - disc);
    let radius_px = 3.0 * sqrt(max(lambda1, lambda2));

    let quad_offset_px = in.quad_pos * radius_px;
    let ndc_offset = (quad_offset_px / splat_params.viewport_size) * 2.0;

    out.clip_position = vec4<f32>(
        p_clip.x + ndc_offset.x * p_clip.w,
        p_clip.y - ndc_offset.y * p_clip.w,
        p_clip.z,
        p_clip.w
    );

    out.delta_pixels = quad_offset_px;
    out.conic = conic;
    out.color = color;
    out.opacity = base_opacity;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    if (in.opacity <= 0.001) {
        discard;
    }

    let d = in.delta_pixels;
    let p = 0.5 * (in.conic.x * d.x * d.x + in.conic.z * d.y * d.y) + in.conic.y * d.x * d.y;

    if (p < 0.0 || p > 4.5) {
        discard;
    }

    let alpha = in.opacity * exp(-p);
    if (alpha < 0.00392) {
        discard;
    }

    return vec4<f32>(in.color, alpha);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gaussian_splat_shader_embedded() {
        assert!(GAUSSIAN_SPLAT_SHADER.contains("struct GaussianParams"));
        assert!(GAUSSIAN_SPLAT_SHADER.contains("splat_scale"));
        assert!(GAUSSIAN_SPLAT_SHADER.contains("opacity_scale"));
        assert!(GAUSSIAN_SPLAT_SHADER.contains("conic"));
        assert!(GAUSSIAN_SPLAT_SHADER.contains("exp(-p)"));
    }
}
