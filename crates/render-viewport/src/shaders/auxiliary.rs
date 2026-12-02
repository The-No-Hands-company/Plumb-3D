pub const WIREFRAME_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};
struct ModelUniform { model: mat4x4<f32>, color: vec4<f32>, material: vec4<f32>, };
@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var<uniform> object: ModelUniform;
struct VertexInput { @location(0) position: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) color: vec4<f32>, };
struct VertexOutput { @builtin(position) clip_position: vec4<f32>, @location(0) color: vec4<f32>, };
@vertex fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos4 = object.model * vec4<f32>(in.position, 1.0);
    var clip = camera.view_proj * world_pos4;
    clip.z -= 0.00018 * clip.w;
    out.clip_position = clip;
    out.color = in.color * object.color;
    return out;
}
@fragment fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> { return in.color; }
"#;

pub const SHADOW_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};
struct ModelUniform { model: mat4x4<f32>, color: vec4<f32>, material: vec4<f32>, };
@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var<uniform> object: ModelUniform;
struct VertexInput { @location(0) position: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) color: vec4<f32>, };
@vertex fn vs_main(in: VertexInput) -> @builtin(position) vec4<f32> {
    return camera.light_view_proj * object.model * vec4<f32>(in.position, 1.0);
}
"#;

pub const SOLID_GIZMO_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};
struct ModelUniform { model: mat4x4<f32>, color: vec4<f32>, material: vec4<f32>, };
@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var<uniform> object: ModelUniform;
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};
@vertex fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos4 = object.model * vec4<f32>(in.position, 1.0);
    out.world_pos = world_pos4.xyz;
    out.clip_position = camera.view_proj * world_pos4;
    out.world_normal = in.normal;
    out.color = in.color * object.color;
    return out;
}
@fragment fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n_len = length(in.world_normal);
    if (n_len < 0.05) {
        return in.color;
    }
    let n = in.world_normal / n_len;
    let view_dir = normalize(camera.eye_pos.xyz - in.world_pos);
    let key_dir = normalize(view_dir * 0.72 + vec3<f32>(0.32, 0.64, 0.28));
    let ndotl = abs(dot(n, key_dir));
    let diff = ndotl * 0.62 + 0.38;
    let h = normalize(key_dir + view_dir);
    let spec = pow(max(abs(dot(n, h)), 0.0), 24.0) * 0.26;
    let rim = pow(1.0 - max(abs(dot(n, view_dir)), 0.0), 2.5) * 0.16;
    return vec4<f32>(in.color.rgb * diff + vec3<f32>(spec + rim), in.color.a);
}
"#;
