// GPU-Driven Meshlet Cluster Pipeline Shaders
// Includes:
// 1. MESHLET_RASTER_SHADER: Cluster rasterization with PBR lighting or false-color cluster visualization
// 2. MESHLET_CULL_SHADER: Compute shader evaluating bounding sphere frustum and normal cone backface culling

pub const MESHLET_RASTER_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};

struct ModelUniform {
    model: mat4x4<f32>,
    color: vec4<f32>,
    material: vec4<f32>, // x: metallic, y: roughness, z: emissive, w: visualize_clusters (1.0 = true)
};

struct MeshletParamsUniform {
    cluster_color: vec4<f32>, // False color assigned to this cluster
    cluster_id: vec4<f32>,    // x: cluster_id, y: visualize_clusters (1.0 = on), zw: unused
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> model: ModelUniform;

@group(2) @binding(0)
var<uniform> meshlet_params: MeshletParamsUniform;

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
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos = model.model * vec4<f32>(in.position, 1.0);
    out.world_pos = world_pos.xyz;
    out.clip_position = camera.view_proj * world_pos;

    // Normal matrix transformation
    let norm_mat = mat3x3<f32>(model.model[0].xyz, model.model[1].xyz, model.model[2].xyz);
    out.world_normal = normalize(norm_mat * in.normal);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

// Deterministic golden-ratio false-color palette generator (Nanite style)
fn cluster_false_color(id: f32) -> vec3<f32> {
    let golden_ratio = 0.61803398875;
    let h = fract(id * golden_ratio);
    let s = 0.85;
    let v = 0.95;

    let c = v * s;
    let x = c * (1.0 - abs((h * 6.0) % 2.0 - 1.0));
    let m = v - c;

    var rgb = vec3<f32>(0.0);
    let hi = u32(h * 6.0) % 6u;
    if (hi == 0u) { rgb = vec3<f32>(c, x, 0.0); }
    else if (hi == 1u) { rgb = vec3<f32>(x, c, 0.0); }
    else if (hi == 2u) { rgb = vec3<f32>(0.0, c, x); }
    else if (hi == 3u) { rgb = vec3<f32>(0.0, x, c); }
    else if (hi == 4u) { rgb = vec3<f32>(x, 0.0, c); }
    else { rgb = vec3<f32>(c, 0.0, x); }

    return rgb + vec3<f32>(m);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let view_dir = normalize(camera.eye_pos.xyz - in.world_pos);

    // If cluster visualization is enabled:
    // mode 1.0 = Cluster ID False Color
    // mode 2.0 = LOD Level Tinting
    if (meshlet_params.cluster_id.y > 1.5) {
        let lod = u32(meshlet_params.cluster_id.z + 0.1);
        var lod_col = vec3<f32>(0.2, 0.6, 1.0); // Level 0: Cyan-Blue
        if (lod == 1u) { lod_col = vec3<f32>(0.2, 0.85, 0.3); } // Level 1: Green
        else if (lod == 2u) { lod_col = vec3<f32>(0.95, 0.85, 0.1); } // Level 2: Yellow
        else if (lod == 3u) { lod_col = vec3<f32>(1.0, 0.5, 0.1); } // Level 3: Orange
        else if (lod >= 4u) { lod_col = vec3<f32>(0.9, 0.2, 0.7); } // Level 4+: Magenta
        let diff = max(dot(n, normalize(vec3<f32>(0.5, 0.8, 0.3))), 0.0) * 0.7 + 0.3;
        return vec4<f32>(lod_col * diff, 1.0);
    } else if (meshlet_params.cluster_id.y > 0.5 || model.material.w > 0.5) {
        let false_col = cluster_false_color(meshlet_params.cluster_id.x);
        let diff = max(dot(n, normalize(vec3<f32>(0.5, 0.8, 0.3))), 0.0) * 0.7 + 0.3;
        return vec4<f32>(false_col * diff, 1.0);
    }

    // Standard 3-point Studio Lighting
    let key_dir = normalize(vec3<f32>(0.577, 0.707, 0.408));
    let fill_dir = normalize(vec3<f32>(-0.6, -0.3, 0.5));
    let rim_dir = normalize(vec3<f32>(-0.2, 0.6, -0.8));

    let key_light = vec3<f32>(1.0, 0.97, 0.92) * max(dot(n, key_dir), 0.0) * 0.75;
    let fill_light = vec3<f32>(0.35, 0.45, 0.65) * max(dot(n, fill_dir), 0.0) * 0.35;
    let rim_light = vec3<f32>(0.5, 0.55, 0.65) * max(dot(n, rim_dir), 0.0) * 0.25;

    let hemi_blend = n.y * 0.5 + 0.5;
    let ambient = mix(vec3<f32>(0.15, 0.16, 0.18), vec3<f32>(0.28, 0.30, 0.34), hemi_blend);

    // GGX specular + Fresnel rim + AgX tone mapping for visual parity with main PBR viewport
    let half_dir = normalize(key_dir + view_dir);
    let n_dot_h = max(dot(n, half_dir), 0.0);
    let rough = clamp(model.material.y, 0.08, 1.0);
    let a = rough * rough;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    let ndf = a2 / max(3.14159265 * denom * denom, 1e-5);
    let spec = ndf * 0.14 * max(dot(n, key_dir), 0.0);
    let fresnel = pow(1.0 - max(dot(n, view_dir), 0.0), 4.0) * 0.12;

    let albedo = in.color.rgb * model.color.rgb;
    let final_color = albedo * (ambient + key_light + fill_light + rim_light + vec3<f32>(fresnel)) + vec3<f32>(spec);

    // AgX tone mapping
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
    var v = agx_mat * max(final_color, vec3<f32>(1e-6));
    let min_ev = -12.47393;
    let max_ev = 4.026069;
    v = clamp(log2(max(v, vec3<f32>(1e-6))), vec3<f32>(min_ev), vec3<f32>(max_ev));
    let t = (v - min_ev) / (max_ev - min_ev);
    let t2 = t * t;
    let t4 = t2 * t2;
    let s = 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2 + 0.1191 * t - 0.00232;
    let mapped = clamp(pow(max(agx_outset * s, vec3<f32>(0.0)), vec3<f32>(2.2)), vec3<f32>(0.0), vec3<f32>(1.0));

    return vec4<f32>(mapped, in.color.a);
}
"#;

pub const MESHLET_CULL_SHADER: &str = r#"
struct MeshletDescriptor {
    center_radius: vec4<f32>,     // xyz = sphere center, w = radius
    cone_axis_cutoff: vec4<f32>,  // xyz = normal cone axis, w = cos(theta) cutoff
    index_offset: u32,
    triangle_count: u32,
    vertex_offset: u32,
    cluster_id: u32,
};

struct CullUniform {
    frustum_planes: array<vec4<f32>, 6>,
    eye_pos: vec4<f32>,
    flags: vec4<u32>, // x: enable_frustum (1/0), y: enable_cone (1/0), z: total_clusters, w: unused
};

@group(0) @binding(0)
var<uniform> cull_params: CullUniform;

@group(0) @binding(1)
var<storage, read> meshlets: array<MeshletDescriptor>;

@group(0) @binding(2)
var<storage, read_write> visibility: array<u32>;

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    if (idx >= cull_params.flags.z) {
        return;
    }

    let m = meshlets[idx];
    let center = m.center_radius.xyz;
    let radius = m.center_radius.w;

    var is_visible: u32 = 1u;

    // 1. Frustum Bounding Sphere Culling
    if (cull_params.flags.x == 1u) {
        for (var i = 0u; i < 6u; i = i + 1u) {
            let p = cull_params.frustum_planes[i];
            let dist = p.x * center.x + p.y * center.y + p.z * center.z + p.w;
            if (dist < -radius) {
                is_visible = 0u;
                break;
            }
        }
    }

    // 2. Cluster Normal Cone Backface Culling
    if (is_visible == 1u && cull_params.flags.y == 1u) {
        let cutoff = m.cone_axis_cutoff.w;
        if (cutoff > 0.0) {
            let to_cluster = center - cull_params.eye_pos.xyz;
            let dist_sq = dot(to_cluster, to_cluster);
            if (dist_sq > 1e-6) {
                let view_dir = to_cluster * inverseSqrt(dist_sq);
                let axis = m.cone_axis_cutoff.xyz;
                let sin_cutoff = sqrt(max(0.0, 1.0 - cutoff * cutoff));
                if (dot(view_dir, axis) >= sin_cutoff) {
                    is_visible = 0u; // All faces in cone face away from camera
                }
            }
        }
    }

    visibility[idx] = is_visible;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meshlet_shaders_embedded() {
        assert!(MESHLET_RASTER_SHADER.contains("cluster_false_color"));
        assert!(MESHLET_RASTER_SHADER.contains("golden_ratio"));
        assert!(MESHLET_RASTER_SHADER.contains("MeshletParamsUniform"));

        assert!(MESHLET_CULL_SHADER.contains("cs_main"));
        assert!(MESHLET_CULL_SHADER.contains("MeshletDescriptor"));
        assert!(MESHLET_CULL_SHADER.contains("sin_cutoff"));
    }
}
