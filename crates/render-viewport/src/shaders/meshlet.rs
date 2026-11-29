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

    let half_dir = normalize(key_dir + view_dir);
    let spec = pow(max(dot(n, half_dir), 0.0), 32.0) * 0.25;

    let albedo = in.color.rgb * model.color.rgb;
    let final_color = albedo * (ambient + key_light + fill_light + rim_light) + vec3<f32>(spec);

    return vec4<f32>(final_color, in.color.a);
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
