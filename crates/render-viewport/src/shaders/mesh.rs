pub const MESH_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    viewport_params: vec4<f32>, // x = shading_mode (0: Studio, 1: Red Wax, 2: Clay, 3: Chrome, 4: Normals, 5: PBR)
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
};

struct ModelUniform {
    model: mat4x4<f32>,
    color: vec4<f32>,
    material: vec4<f32>, // x: metallic, y: roughness, z: emissive, w: texture_pattern (0: None, 1: Checker, 2: Grid, 3: Triplanar)
};

struct GpuLight {
    position: vec4<f32>,    // xyz = position, w = light_type (0: Directional, 1: Point, 2: Spot)
    direction: vec4<f32>,   // xyz = normalized direction, w = range
    color: vec4<f32>,       // rgb = color, w = intensity
    spot_params: vec4<f32>, // x = cos(inner_angle), y = cos(outer_angle), z = enabled (1.0/0.0), w = unused
};

struct LightsUniform {
    lights: array<GpuLight, 8>,
    light_count: vec4<u32>, // x = count, y = lighting_mode, zw = padding
    clip_min: vec4<f32>,    // xyz = world min, w > 0.5 enables clipping
    clip_max: vec4<f32>,    // xyz = world max
};

@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var<uniform> object: ModelUniform;
@group(2) @binding(0) var<uniform> scene_lights: LightsUniform;
@group(2) @binding(1) var shadow_texture: texture_depth_2d;
@group(2) @binding(2) var shadow_sampler: sampler_comparison;
@group(2) @binding(3) var env_texture: texture_2d<f32>;
@group(2) @binding(4) var env_sampler: sampler;
@group(3) @binding(0) var albedo_tex: texture_2d<f32>;
@group(3) @binding(1) var albedo_samp: sampler;
@group(3) @binding(2) var normal_tex: texture_2d<f32>;
@group(3) @binding(3) var normal_samp: sampler;
@group(3) @binding(4) var rm_tex: texture_2d<f32>;
@group(3) @binding(5) var rm_samp: sampler;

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
    let world_pos4 = object.model * vec4<f32>(in.position, 1.0);
    out.world_pos = world_pos4.xyz;
    out.clip_position = camera.view_proj * world_pos4;
    
    // Exact cofactor (adjugate-transpose) normal transform for arbitrary non-uniform scales
    let m0 = object.model[0].xyz;
    let m1 = object.model[1].xyz;
    let m2 = object.model[2].xyz;
    let cofactor = mat3x3<f32>(cross(m1, m2), cross(m2, m0), cross(m0, m1));
    out.world_normal = normalize(cofactor * in.normal);
    out.uv = in.uv;
    out.color = in.color * object.color;
    return out;
}

fn distribution_ggx(n: vec3<f32>, h: vec3<f32>, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let n_dot_h = max(dot(n, h), 0.0);
    let n_dot_h2 = n_dot_h * n_dot_h;
    let denom = (n_dot_h2 * (a2 - 1.0) + 1.0);
    return a2 / (3.14159265 * denom * denom);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = (roughness + 1.0);
    let k = (r * r) / 8.0;
    return n_dot_v / (n_dot_v * (1.0 - k) + k);
}

fn geometry_smith(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
    let n_dot_v = max(dot(n, v), 0.0);
    let n_dot_l = max(dot(n, l), 0.0);
    let ggx2 = geometry_schlick_ggx(n_dot_v, roughness);
    let ggx1 = geometry_schlick_ggx(n_dot_l, roughness);
    return ggx1 * ggx2;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn fresnel_schlick_roughness(cos_theta: f32, f0: vec3<f32>, roughness: f32) -> vec3<f32> {
    return f0 + (max(vec3<f32>(1.0 - roughness), f0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn sample_studio_env(dir: vec3<f32>, roughness: f32) -> vec3<f32> {
    let packed_zw = scene_lights.light_count.zw;
    let rot_deg = f32(packed_zw.x & 0xFFFFu);
    let preset = (packed_zw.x >> 16u) & 0xFu;
    let has_hdri = ((packed_zw.x >> 20u) & 1u) != 0u;
    let inten_raw = packed_zw.y >> 16u;
    let env_intensity = select(f32(inten_raw) / 100.0, 1.0, inten_raw == 0u);
    let rad = rot_deg * 0.0174532925;
    let ca = cos(rad);
    let sa = sin(rad);
    let rdir = normalize(vec3<f32>(dir.x * ca - dir.z * sa, dir.y, dir.x * sa + dir.z * ca));

    if (has_hdri) {
        let u = atan2(rdir.z, rdir.x) * 0.15915494 + 0.5;
        let v = acos(clamp(rdir.y, -1.0, 1.0)) * 0.31830989;
        return textureSampleLevel(env_texture, env_sampler, vec2<f32>(u, v), roughness * 3.0).rgb * env_intensity;
    }

    let y = clamp(rdir.y, -1.0, 1.0);
    var floor_col = vec3<f32>(0.10, 0.11, 0.13);
    var horizon_col = vec3<f32>(0.26, 0.29, 0.35);
    var zenith_col = vec3<f32>(0.46, 0.54, 0.66);
    var box1_col = vec3<f32>(1.0, 0.96, 0.90);
    var box2_col = vec3<f32>(0.60, 0.76, 1.0);
    if (preset == 1u) {
        floor_col = vec3<f32>(0.16, 0.14, 0.10);
        horizon_col = vec3<f32>(0.55, 0.68, 0.85);
        zenith_col = vec3<f32>(0.24, 0.48, 0.92);
        box1_col = vec3<f32>(1.35, 1.18, 0.92);
        box2_col = vec3<f32>(0.45, 0.65, 0.95);
    } else if (preset == 2u) {
        floor_col = vec3<f32>(0.06, 0.05, 0.05);
        horizon_col = vec3<f32>(0.22, 0.12, 0.08);
        zenith_col = vec3<f32>(0.09, 0.11, 0.18);
        box1_col = vec3<f32>(1.45, 0.68, 0.24);
        box2_col = vec3<f32>(0.28, 0.42, 0.72);
    } else if (preset == 3u) {
        floor_col = vec3<f32>(0.15, 0.16, 0.17);
        horizon_col = vec3<f32>(0.42, 0.46, 0.50);
        zenith_col = vec3<f32>(0.55, 0.60, 0.66);
        box1_col = vec3<f32>(0.85, 0.88, 0.92);
        box2_col = vec3<f32>(0.72, 0.78, 0.84);
    }

    let sky = mix(horizon_col, zenith_col, pow(max(y, 0.0), 0.65));
    var env = select(mix(horizon_col, floor_col, pow(max(-y, 0.0), 0.55)), sky, y >= 0.0);

    // Dual studio softboxes (sharp at low roughness, broad diffuse lobe at high roughness)
    let box_pow = mix(28.0, 2.0, roughness * roughness);
    let box_gain = mix(1.45, 0.35, roughness);
    let box1_dir = normalize(vec3<f32>(0.55, 0.72, 0.42));
    let box2_dir = normalize(vec3<f32>(-0.68, 0.45, -0.58));
    let box1 = pow(max(dot(rdir, box1_dir), 0.0), box_pow) * box1_col * box_gain;
    let box2 = pow(max(dot(rdir, box2_dir), 0.0), box_pow * 0.75) * box2_col * (box_gain * 0.72);
    env += box1 + box2;
    return env * env_intensity;
}

fn env_brdf_approx(f0: vec3<f32>, roughness: f32, n_dot_v: f32) -> vec3<f32> {
    let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let r = roughness * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
    let ab = vec2<f32>(-1.04, 1.04) * a004 + r.zw;
    return f0 * ab.x + vec3<f32>(ab.y);
}

fn eval_pbr_ibl(
    normal: vec3<f32>,
    geom_normal: vec3<f32>,
    v: vec3<f32>,
    n_dot_v: f32,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    f0: vec3<f32>,
) -> vec3<f32> {
    let f_ibl = fresnel_schlick_roughness(n_dot_v, f0, roughness);
    let k_d = (vec3<f32>(1.0) - f_ibl) * (1.0 - metallic);
    let hemi = clamp(normal.y * 0.5 + 0.5, 0.0, 1.0);
    let gi_bounce = mix(vec3<f32>(0.14, 0.13, 0.12), vec3<f32>(0.28, 0.34, 0.44), hemi);
    let irradiance = sample_studio_env(normal, 1.0) * 0.65 + gi_bounce * 0.35;
    let diffuse = irradiance * albedo * 0.56;
    let refl = reflect(-v, normal);
    let prefiltered = sample_studio_env(refl, roughness);
    let spec_brdf = env_brdf_approx(f0, roughness, n_dot_v);
    // Multi-scattering energy compensation (Fdez-Aguera) + Lagarde specular horizon occlusion
    let f_avg = f0 + (vec3<f32>(1.0) - f0) / 21.0;
    let ess = clamp(max(spec_brdf.r, max(spec_brdf.g, spec_brdf.b)), 0.05, 1.0);
    let multi_scatter = vec3<f32>(1.0) + f_avg * ((1.0 - ess) / ess) * roughness * 0.65;
    let horizon = clamp(1.0 + dot(refl, geom_normal), 0.0, 1.0);
    let horizon_occ = horizon * horizon;
    return k_d * diffuse + prefiltered * spec_brdf * multi_scatter * horizon_occ;
}

fn eval_pbr_direct(
    normal: vec3<f32>,
    v: vec3<f32>,
    n_dot_v: f32,
    l_dir: vec3<f32>,
    radiance: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    f0: vec3<f32>,
    clearcoat: f32,
) -> vec3<f32> {
    let n_dot_l = max(dot(normal, l_dir), 0.0);
    if (n_dot_l <= 0.0 || length(radiance) <= 1e-4) {
        return vec3<f32>(0.0);
    }
    let h = normalize(v + l_dir);
    let ndf = distribution_ggx(normal, h, roughness);
    let g = geometry_smith(normal, v, l_dir, roughness);
    let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
    let k_d = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    let spec_brdf = env_brdf_approx(f0, roughness, n_dot_v);
    let ess = clamp(max(spec_brdf.r, max(spec_brdf.g, spec_brdf.b)), 0.05, 1.0);
    let multi_scatter = vec3<f32>(1.0) + f0 * ((1.0 - ess) / ess) * roughness * 0.5;
    let spec = ((ndf * g * f) / (4.0 * n_dot_v * n_dot_l + 1e-4)) * multi_scatter;
    // Dielectric clearcoat micro-lobe (IOR 1.5, roughness 0.08)
    let coat_strength = clamp(clearcoat, 0.0, 1.0);
    let coat_ndf = distribution_ggx(normal, h, 0.08);
    let coat_g = geometry_smith(normal, v, l_dir, 0.08);
    let coat_f = fresnel_schlick(max(dot(h, v), 0.0), vec3<f32>(0.04));
    let coat_spec = (coat_ndf * coat_g * coat_f) / (4.0 * n_dot_v * n_dot_l + 1e-4) * coat_strength;
    return (k_d * albedo / 3.14159265 + spec + coat_spec) * radiance * n_dot_l;
}

fn calculate_shadow(world_pos: vec3<f32>, normal: vec3<f32>, light_dir: vec3<f32>) -> f32 {
    let light_space_pos = camera.light_view_proj * vec4<f32>(world_pos, 1.0);
    let proj_coords = light_space_pos.xyz / light_space_pos.w;
    
    // Convert NDC [-1, 1] to UV [0, 1] (y is flipped in texture space)
    let shadow_uv = vec2<f32>(
        proj_coords.x * 0.5 + 0.5,
        -proj_coords.y * 0.5 + 0.5
    );
    let shadow_z = proj_coords.z;

    // Fragments outside light frustum are treated as unshadowed
    if (shadow_uv.x < 0.0 || shadow_uv.x > 1.0 ||
        shadow_uv.y < 0.0 || shadow_uv.y > 1.0 ||
        shadow_z < 0.0 || shadow_z > 1.0) {
        return 1.0;
    }

    // Slope-scaled depth bias to eliminate acne and moire artifacts
    let bias = max(0.002 * (1.0 - dot(normal, light_dir)), 0.0005);
    let comp_depth = shadow_z - bias;

    // 16-tap rotated Poisson Disk PCF for alias-free soft shadow penumbras
    var shadow = 0.0;
    let texel = 1.75 / 2048.0;
    let ign = fract(52.9829189 * fract(dot(shadow_uv * 2048.0, vec2<f32>(0.06711056, 0.00583715))));
    let ang = ign * 6.2831853;
    let ca = cos(ang);
    let sa = sin(ang);
    var poisson = array<vec2<f32>, 16>(
        vec2<f32>(-0.94201624, -0.39906216), vec2<f32>(0.94558609, -0.76890725),
        vec2<f32>(-0.09418410, -0.92938870), vec2<f32>(0.34495938, 0.29387760),
        vec2<f32>(-0.91588581, 0.45771432), vec2<f32>(-0.81544232, -0.87912464),
        vec2<f32>(-0.38277543, 0.27676845), vec2<f32>(0.97484398, 0.75648379),
        vec2<f32>(0.44323325, -0.97511554), vec2<f32>(0.53742981, -0.47373420),
        vec2<f32>(-0.26496911, -0.41893023), vec2<f32>(0.79197514, 0.19090188),
        vec2<f32>(-0.24188840, 0.99706507), vec2<f32>(-0.81409955, 0.91437590),
        vec2<f32>(0.19984126, 0.78641367), vec2<f32>(0.14383161, -0.14100790)
    );
    for (var i = 0u; i < 16u; i = i + 1u) {
        let p = poisson[i];
        let rot = vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca) * texel;
        shadow += textureSampleCompare(shadow_texture, shadow_sampler, shadow_uv + rot, comp_depth);
    }
    return shadow / 16.0;
}

fn compute_selection_rim(normal: vec3<f32>, view_dir: vec3<f32>, raw_mat_w: u32) -> vec3<f32> {
    let is_selected = (raw_mat_w & 16u) != 0u;
    if (!is_selected) {
        return vec3<f32>(0.0);
    }
    let is_active = (raw_mat_w & 32u) != 0u;
    let fres = smoothstep(0.45, 0.92, 1.0 - max(dot(normal, view_dir), 0.0));
    let rim_col = select(vec3<f32>(0.95, 0.44, 0.12), vec3<f32>(1.0, 0.68, 0.16), is_active);
    return rim_col * (fres * select(0.55, 0.85, is_active));
}

fn agx_default_contrast(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    let x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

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
    v = (v - min_ev) / (max_ev - min_ev);
    v = agx_default_contrast(v);
    v = agx_outset * v;
    return clamp(pow(max(v, vec3<f32>(0.0)), vec3<f32>(2.2)), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn apply_tonemapping(color: vec3<f32>, normal: vec3<f32>, exposure: f32, tonemap_mode: u32, cavity: f32) -> vec3<f32> {
    var c = color;
    if (cavity > 0.01) {
        let dn = dpdx(normal).x + dpdy(normal).y;
        let curv = clamp(dn * 2.8 * cavity, -0.75, 0.75);
        let crevice_dark = 1.0 + curv * 0.65;
        let ridge_lift = vec3<f32>(curv * 0.32);
        c = select(c * crevice_dark, c + ridge_lift, curv > 0.0);
    }
    let exp_col = max(c, vec3<f32>(0.0)) * max(exposure, 0.01);
    if (tonemap_mode == 1u) {
        return exp_col / (exp_col + vec3<f32>(1.0));
    } else if (tonemap_mode == 2u) {
        let a = 2.51; let b = 0.03; let c_k = 2.43; let d = 0.59; let e = 0.14;
        return clamp((exp_col * (a * exp_col + b)) / (exp_col * (c_k * exp_col + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
    } else if (tonemap_mode == 3u) {
        return agx_tonemap(exp_col);
    }
    return exp_col;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    if (scene_lights.clip_min.w > 0.5) {
        if (any(in.world_pos < scene_lights.clip_min.xyz) || any(in.world_pos > scene_lights.clip_max.xyz)) {
            discard;
        }
    }
    let view_dir = normalize(camera.eye_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);

    // Two-sided lighting for DCC viewports
    let geom_normal = select(-n, n, dot(n, view_dir) > 0.0);
    var normal = geom_normal;

    // Tangent-space normal mapping via screen-space cotangent frame
    let map_norm_raw = textureSample(normal_tex, normal_samp, in.uv).xyz * 2.0 - 1.0;
    if (abs(map_norm_raw.x) > 0.02 || abs(map_norm_raw.y) > 0.02) {
        let dp1 = dpdx(in.world_pos);
        let dp2 = dpdy(in.world_pos);
        let duv1 = dpdx(in.uv);
        let duv2 = dpdy(in.uv);
        let dp2perp = cross(dp2, normal);
        let dp1perp = cross(normal, dp1);
        let t = dp2perp * duv1.x + dp1perp * duv2.x;
        let b = dp2perp * duv1.y + dp1perp * duv2.y;
        let invmax = inverseSqrt(max(dot(t, t), dot(b, b)) + 1e-6);
        let tbn = mat3x3<f32>(t * invmax, b * invmax, normal);
        normal = normalize(tbn * map_norm_raw);
    }

    let mode = u32(camera.viewport_params.x + 0.5);
    let exposure = max(camera.viewport_params.y, 0.01);
    let tonemap_mode = u32(camera.viewport_params.z + 0.5);
    let cavity = camera.viewport_params.w;

    // Two-tier lighting mode: 0=Auto, 1=1-Light Headlight, 2=2-Light Modeling Rig, 3=Scene Only
    let lighting_mode = scene_lights.light_count.y;
    let use_scene_lights = (lighting_mode == 3u) || (lighting_mode == 0u && scene_lights.light_count.x > 0u);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(view_dir.y) > 0.99);
    let cam_right = normalize(cross(up_ref, view_dir));
    let cam_up = cross(view_dir, cam_right);

    // Procedural Surface Textures & Sampled Albedo
    let tex_sample = textureSample(albedo_tex, albedo_samp, in.uv);
    var albedo = in.color.rgb * tex_sample.rgb;
    let raw_mat_w = u32(object.material.w + 0.5);
    let tex_pattern = raw_mat_w & 15u;
    let sel_rim = compute_selection_rim(normal, view_dir, raw_mat_w);
    if (tex_pattern == 1u) {
        let check_uv = floor(in.uv * 16.0);
        let check = (check_uv.x + check_uv.y) % 2.0;
        let c_factor = mix(0.35, 1.0, check);
        albedo = albedo * c_factor;
    } else if (tex_pattern == 2u) {
        let grid_uv = fract(in.uv * 10.0);
        let edge = min(grid_uv.x, grid_uv.y);
        let is_line = smoothstep(0.06, 0.0, edge);
        albedo = mix(albedo, vec3<f32>(1.0, 1.0, 1.0), is_line * 0.75);
    } else if (tex_pattern == 3u) {
        let abs_n = abs(normal);
        var tp_uv = in.world_pos.xz;
        if (abs_n.x > abs_n.y && abs_n.x > abs_n.z) {
            tp_uv = in.world_pos.yz;
        } else if (abs_n.z > abs_n.x && abs_n.z > abs_n.y) {
            tp_uv = in.world_pos.xy;
        }
        let tp_grid = fract(tp_uv * 2.0);
        let tp_edge = min(tp_grid.x, tp_grid.y);
        let is_tp_line = smoothstep(0.04, 0.0, tp_edge);
        albedo = mix(albedo, vec3<f32>(0.9, 0.95, 1.0), is_tp_line * 0.7);
    } else if (tex_pattern == 4u) {
        let center = vec2<f32>(0.5, 0.5);
        let dist = length(in.uv - center) * 16.0;
        let s = sin(dist * 6.2831853) * 0.5 + 0.5;
        albedo = mix(albedo * 0.25, albedo, s);
    } else if (tex_pattern == 5u) {
        let p = in.uv * 8.0;
        let n = fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
        let m = sin((p.x + p.y + n * 2.0) * 3.14159) * 0.5 + 0.5;
        albedo = mix(albedo, vec3<f32>(0.95, 0.95, 0.98), m * 0.7);
    }

    // Shading Mode 4: Normal Vector Inspection
    if (mode == 4u) {
        let norm_col = normal * 0.5 + vec3<f32>(0.5);
        return vec4<f32>(norm_col, in.color.a);
    }

    // Shading Mode 5: PBR Cook-Torrance Microfacet GGX Specular
    if (mode == 5u) {
        let rm_sample = textureSample(rm_tex, rm_samp, in.uv);
        let metallic = clamp(object.material.x * rm_sample.b, 0.0, 1.0);
        let roughness = clamp(object.material.y * rm_sample.g, 0.04, 1.0);
        let emissive = object.material.z;
        let clearcoat = f32((raw_mat_w >> 8u) & 255u) / 255.0;

        let f0 = mix(vec3<f32>(0.04, 0.04, 0.04), albedo, metallic);
        let v = view_dir;
        let n_dot_v = max(dot(normal, v), 1e-4);

        var lo = vec3<f32>(0.0);

        if (use_scene_lights) {
            // Dynamic scene lights
            let num_lights = min(scene_lights.light_count.x, 8u);
            for (var i = 0u; i < num_lights; i = i + 1u) {
                let light = scene_lights.lights[i];
                let l_type = u32(light.position.w + 0.5);
                let l_col = light.color.rgb;
                let l_intensity = light.color.w;
                let l_range = max(light.direction.w, 0.01);

                var l_dir = vec3<f32>(0.0);
                var attenuation = 1.0;
                var shadow_factor = 1.0;

                if (l_type == 0u) {
                    l_dir = normalize(-light.direction.xyz);
                    attenuation = 1.0;
                    shadow_factor = calculate_shadow(in.world_pos, normal, l_dir);
                } else {
                    let to_l = light.position.xyz - in.world_pos;
                    let dist = length(to_l);
                    l_dir = normalize(to_l);
                    let d_over_r = clamp(dist / l_range, 0.0, 1.0);
                    let win = clamp(1.0 - d_over_r * d_over_r * d_over_r * d_over_r, 0.0, 1.0);
                    attenuation = (win * win) / (dist * dist + 1.0);

                    if (l_type == 2u) {
                        let cos_inner = light.spot_params.x;
                        let cos_outer = light.spot_params.y;
                        let spot_cos = dot(-l_dir, normalize(light.direction.xyz));
                        let s_factor = clamp((spot_cos - cos_outer) / max(cos_inner - cos_outer, 1e-4), 0.0, 1.0);
                        attenuation = attenuation * smoothstep(0.0, 1.0, s_factor);
                    }
                }

                let radiance = l_col * (l_intensity * attenuation * shadow_factor);
                lo += eval_pbr_direct(normal, v, n_dot_v, l_dir, radiance, albedo, metallic, roughness, f0, clearcoat);
            }
        } else if (lighting_mode == 1u) {
            // 1-Light Camera Headlight (Maya / Wings 3D modeling style)
            let l1 = normalize(view_dir * 0.85 + cam_right * 0.25 + cam_up * 0.45);
            let shadow1 = calculate_shadow(in.world_pos, normal, l1);
            let l1_col = vec3<f32>(1.0, 0.99, 0.96) * (2.2 * shadow1);
            lo += eval_pbr_direct(normal, v, n_dot_v, l1, l1_col, albedo, metallic, roughness, f0, clearcoat);
        } else {
            // Default 2-Light Camera-Locked Key/Fill Rig (3ds Max / modeling readability)
            let l1 = normalize(view_dir * 0.65 + cam_right * 0.55 + cam_up * 0.52);
            let shadow1 = calculate_shadow(in.world_pos, normal, l1);
            let l1_col = vec3<f32>(1.0, 0.98, 0.95) * (2.3 * shadow1);
            lo += eval_pbr_direct(normal, v, n_dot_v, l1, l1_col, albedo, metallic, roughness, f0, clearcoat);

            let l2 = normalize(-view_dir * 0.25 - cam_right * 0.72 - cam_up * 0.42);
            let l2_col = vec3<f32>(0.55, 0.70, 0.92) * 1.15;
            lo += eval_pbr_direct(normal, v, n_dot_v, l2, l2_col, albedo, metallic, roughness, f0, clearcoat);
        }

        let ambient = eval_pbr_ibl(normal, geom_normal, v, n_dot_v, albedo, metallic, roughness, f0);
        let bloom_raw = scene_lights.light_count.w & 0xFFFFu;
        let bloom_gain = select(f32(bloom_raw) / 100.0, 0.35, scene_lights.light_count.w == 0u);
        let emi_glow = albedo * emissive * (1.0 + bloom_gain * 1.8);
        let final_pbr = ambient + lo + emi_glow + sel_rim;
        return vec4<f32>(apply_tonemapping(final_pbr, normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Camera view-space basis for procedural MatCaps (cam_right / cam_up computed above)
    let nx = dot(normal, cam_right);
    let ny = dot(normal, cam_up);
    let nz = dot(normal, view_dir);

    // Shading Mode 1: MatCap Red Wax (ZBrush / Blender Sculpting standard)
    let matcap_tint = clamp(albedo / vec3<f32>(0.72), vec3<f32>(0.15), vec3<f32>(1.35));
    if (mode == 1u) {
        let base_red = vec3<f32>(0.78, 0.24, 0.19);
        let dark_crevice = vec3<f32>(0.24, 0.06, 0.05);
        let cool_bounce = vec3<f32>(0.22, 0.14, 0.18);
        let light_rim = vec3<f32>(0.96, 0.56, 0.44);

        let hemi = ny * 0.5 + 0.5;
        let bounce = max(-nx * 0.45 - ny * 0.65, 0.0) * 0.22;
        let diffuse = mix(dark_crevice, base_red, hemi) + cool_bounce * bounce;

        // Warm directional highlight + subsurface wrap
        let high_coord = max(nx * 0.35 + ny * 0.75 + nz * 0.52, 0.0);
        let spec = pow(high_coord, 30.0) * vec3<f32>(1.0, 0.9, 0.8) * 0.62;
        let rim = pow(1.0 - max(nz, 0.0), 3.0) * light_rim * 0.42;

        let final_wax = (diffuse + spec + rim) * matcap_tint + sel_rim;
        return vec4<f32>(apply_tonemapping(final_wax, normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Shading Mode 2: MatCap Clay (Neutral Studio Clay for clean geometry evaluation)
    if (mode == 2u) {
        let clay_dark = vec3<f32>(0.34, 0.32, 0.30);
        let clay_mid = vec3<f32>(0.70, 0.66, 0.61);
        let clay_high = vec3<f32>(0.94, 0.90, 0.84);

        let hemi = ny * 0.5 + 0.5;
        let bounce = max(-nx * 0.45 - ny * 0.65, 0.0) * 0.16;
        let diffuse = mix(clay_dark, clay_mid, hemi) + vec3<f32>(0.28, 0.33, 0.40) * bounce;
        let high_coord = max(nx * 0.4 + ny * 0.72 + nz * 0.58, 0.0);
        let spec = pow(high_coord, 26.0) * clay_high * 0.42;
        let rim = pow(1.0 - max(nz, 0.0), 3.4) * 0.22;

        let final_clay = (diffuse + spec + vec3<f32>(rim)) * matcap_tint + sel_rim;
        return vec4<f32>(apply_tonemapping(final_clay, normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Shading Mode 9: Custom Image-Based Spherical MatCap
    if (mode == 9u) {
        let matcap_uv = clamp(vec2<f32>(nx * 0.48 + 0.5, 0.5 - ny * 0.48), vec2<f32>(0.01), vec2<f32>(0.99));
        let matcap_col = textureSampleLevel(albedo_tex, albedo_samp, matcap_uv, 0.0).rgb;
        return vec4<f32>(apply_tonemapping(matcap_col + sel_rim, normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Shading Mode 3: MatCap Chrome (Surface continuity and reflection inspection)
    if (mode == 3u) {
        let r = reflect(-view_dir, normal);
        let horizon = smoothstep(-0.08, 0.08, r.y);
        let sky = mix(vec3<f32>(0.15, 0.18, 0.25), vec3<f32>(0.85, 0.92, 1.0), horizon);
        let ground = mix(vec3<f32>(0.08, 0.07, 0.06), vec3<f32>(0.35, 0.32, 0.30), 1.0 - horizon);
        let env = mix(ground, sky, horizon);

        let high_dot = max(dot(r, normalize(vec3<f32>(0.5, 0.8, 0.3))), 0.0);
        let sun = pow(high_dot, 64.0) * vec3<f32>(1.0, 1.0, 1.0);
        let fresnel = pow(1.0 - max(nz, 0.0), 4.0) * 0.3;
        return vec4<f32>(apply_tonemapping(env + sun + vec3<f32>(fresnel), normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Shading Mode 6: Zebra Curvature & Reflection Lines (Class-A Surfacing)
    if (mode == 6u) {
        let r = reflect(-view_dir, normal);
        let stripe = sin(r.y * 48.0) * 0.5 + 0.5;
        let s_val = smoothstep(0.42, 0.58, stripe);
        let zebra_col = mix(vec3<f32>(0.04, 0.04, 0.04), vec3<f32>(0.96, 0.96, 0.96), s_val);
        let fresnel = pow(1.0 - max(nz, 0.0), 3.0) * 0.2;
        return vec4<f32>(apply_tonemapping(zebra_col + vec3<f32>(fresnel), normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    // Shading Mode 7: Realtime Screen-Space Gaussian Curvature Heatmap (Class-A Surfacing)
    if (mode == 7u) {
        let dNdx = dpdx(normal);
        let dNdy = dpdy(normal);
        let dPdx = dpdx(in.world_pos);
        let dPdy = dpdy(in.world_pos);
        let E = dot(dPdx, dPdx);
        let F = dot(dPdx, dPdy);
        let G = dot(dPdy, dPdy);
        let detI = max(E * G - F * F, 1e-8);
        let e = -dot(dPdx, dNdx);
        let f = -0.5 * (dot(dPdx, dNdy) + dot(dPdy, dNdx));
        let g = -dot(dPdy, dNdy);
        let detII = e * g - f * f;
        let K = clamp(detII / detI * 0.1, -1.0, 1.0);
        let t = K * 0.5 + 0.5;
        let r_c = clamp(2.0 * t - 0.5, 0.0, 1.0);
        let g_c = select(clamp(2.0 * (1.0 - t), 0.0, 1.0), clamp(2.0 * t, 0.0, 1.0), t < 0.5);
        let b_c = clamp(1.5 - 2.0 * t, 0.0, 1.0);
        let curv_col = vec3<f32>(r_c, g_c, b_c);
        let diff = max(dot(normal, normalize(vec3<f32>(0.5, 0.8, 0.3))), 0.2);
        return vec4<f32>(curv_col * diff, in.color.a);
    }

    // Shading Mode 8: Realtime Screen-Space Mean Curvature Heatmap (Class-A Surfacing)
    if (mode == 8u) {
        let dNdx = dpdx(normal);
        let dNdy = dpdy(normal);
        let dPdx = dpdx(in.world_pos);
        let dPdy = dpdy(in.world_pos);
        let E = dot(dPdx, dPdx);
        let F = dot(dPdx, dPdy);
        let G = dot(dPdy, dPdy);
        let detI = max(E * G - F * F, 1e-8);
        let e = -dot(dPdx, dNdx);
        let f = -0.5 * (dot(dPdx, dNdy) + dot(dPdy, dNdx));
        let g = -dot(dPdy, dNdy);
        let H = clamp((e * G - 2.0 * f * F + g * E) / (2.0 * detI) * 0.2, -1.0, 1.0);
        let t = H * 0.5 + 0.5;
        let r_c = clamp(2.0 * t - 0.5, 0.0, 1.0);
        let g_c = select(clamp(2.0 * (1.0 - t), 0.0, 1.0), clamp(2.0 * t, 0.0, 1.0), t < 0.5);
        let b_c = clamp(1.5 - 2.0 * t, 0.0, 1.0);
        let curv_col = vec3<f32>(r_c, g_c, b_c);
        let diff = max(dot(normal, normalize(vec3<f32>(0.5, 0.8, 0.3))), 0.2);
        return vec4<f32>(curv_col * diff, in.color.a);
    }

    // Default Shading Mode 0: Two-Tier Modeling Lighting or Active Scene Lights
    if (use_scene_lights) {
        var accum_diffuse = vec3<f32>(0.0);
        var accum_spec = vec3<f32>(0.0);
        let num_lights = min(scene_lights.light_count.x, 8u);
        for (var i = 0u; i < num_lights; i = i + 1u) {
            let light = scene_lights.lights[i];
            let l_type = u32(light.position.w + 0.5);
            let l_col = light.color.rgb;
            let l_intensity = light.color.w;
            let l_range = max(light.direction.w, 0.01);

            var l_dir = vec3<f32>(0.0);
            var attenuation = 1.0;
            var shadow_factor = 1.0;

            if (l_type == 0u) {
                l_dir = normalize(-light.direction.xyz);
                shadow_factor = calculate_shadow(in.world_pos, normal, l_dir);
            } else {
                let to_l = light.position.xyz - in.world_pos;
                let dist = length(to_l);
                l_dir = normalize(to_l);
                let d_over_r = clamp(dist / l_range, 0.0, 1.0);
                let win = clamp(1.0 - d_over_r * d_over_r * d_over_r * d_over_r, 0.0, 1.0);
                attenuation = (win * win) / (dist * dist + 1.0);

                if (l_type == 2u) {
                    let cos_inner = light.spot_params.x;
                    let cos_outer = light.spot_params.y;
                    let spot_cos = dot(-l_dir, normalize(light.direction.xyz));
                    let s_factor = clamp((spot_cos - cos_outer) / max(cos_inner - cos_outer, 1e-4), 0.0, 1.0);
                    attenuation = attenuation * smoothstep(0.0, 1.0, s_factor);
                }
            }

            let n_dot_l = max(dot(normal, l_dir), 0.0);
            let half_dir = normalize(l_dir + view_dir);
            let spec = pow(max(dot(normal, half_dir), 0.0), 32.0) * 0.35 * shadow_factor;
            let rad = l_col * (l_intensity * attenuation * shadow_factor);
            accum_diffuse += rad * n_dot_l;
            accum_spec += rad * spec;
        }

        let hemi_blend = normal.y * 0.5 + 0.5;
        let ambient = mix(vec3<f32>(0.12, 0.13, 0.15), vec3<f32>(0.22, 0.24, 0.28), hemi_blend);
        let fresnel = pow(1.0 - max(dot(normal, view_dir), 0.0), 4.0) * 0.15;
        let final_color = albedo * (ambient + accum_diffuse + vec3<f32>(fresnel)) + accum_spec;
        return vec4<f32>(apply_tonemapping(final_color, normal, exposure, tonemap_mode, cavity), in.color.a);
    }

    let key_dir = select(
        normalize(view_dir * 0.65 + cam_right * 0.55 + cam_up * 0.52),
        normalize(view_dir * 0.85 + cam_right * 0.25 + cam_up * 0.45),
        lighting_mode == 1u,
    );
    let shadow_key = calculate_shadow(in.world_pos, normal, key_dir);
    let fill_dir = normalize(-view_dir * 0.25 - cam_right * 0.72 - cam_up * 0.42);
    let rim_dir = normalize(-view_dir * 0.60 + cam_up * 0.70 - cam_right * 0.35);

    // Key light (warm white, camera-locked)
    let key_diff = max(dot(normal, key_dir), 0.0);
    let key_light = vec3<f32>(1.0, 0.97, 0.93) * (key_diff * 0.80 * shadow_key);

    // Opposite fill light (active in 2-light modeling rig so backfaces & undersides stay readable)
    let fill_weight = select(0.42, 0.08, lighting_mode == 1u);
    let fill_diff = max(dot(normal, fill_dir), 0.0);
    let fill_light = vec3<f32>(0.45, 0.58, 0.78) * (fill_diff * fill_weight);

    // Subtle Rim / Back light
    let rim_diff = max(dot(normal, rim_dir), 0.0);
    let rim_light = vec3<f32>(0.5, 0.56, 0.68) * (rim_diff * 0.22);

    // Hemispherical Studio IBL Ambient + subtle roughness-aware environment reflection
    let studio_rough = clamp(object.material.y, 0.12, 0.85);
    let studio_metal = clamp(object.material.x, 0.0, 1.0);
    let studio_irrad = sample_studio_env(normal, 1.0) * 0.45;
    let studio_refl = sample_studio_env(reflect(-view_dir, normal), studio_rough);
    let n_dot_v_s = max(dot(normal, view_dir), 1e-4);
    let f_studio = fresnel_schlick_roughness(n_dot_v_s, mix(vec3<f32>(0.04), albedo, studio_metal), studio_rough);

    // GGX Specular highlight on key light for crisp bevel/chamfer readability
    let half_dir = normalize(key_dir + view_dir);
    let ndf_s = distribution_ggx(normal, half_dir, studio_rough);
    let spec_s = ndf_s * (0.14 * shadow_key) * max(dot(normal, key_dir), 0.0);

    // Subtle Fresnel edge rim
    let fresnel = pow(1.0 - n_dot_v_s, 4.0) * 0.14;

    let lighting = studio_irrad + key_light + fill_light + rim_light + vec3<f32>(fresnel);
    let final_color = albedo * (1.0 - studio_metal * 0.65) * lighting + studio_refl * f_studio * 0.65 + vec3<f32>(spec_s) + sel_rim;
    return vec4<f32>(apply_tonemapping(final_color, normal, exposure, tonemap_mode, cavity), in.color.a);
}
"#;

#[must_use]
pub fn build_udim_mesh_shader() -> String {
    let mut wgsl = MESH_SHADER.replace(
        "@group(3) @binding(0) var albedo_tex: texture_2d<f32>;
@group(3) @binding(1) var albedo_samp: sampler;
@group(3) @binding(2) var normal_tex: texture_2d<f32>;
@group(3) @binding(3) var normal_samp: sampler;
@group(3) @binding(4) var rm_tex: texture_2d<f32>;
@group(3) @binding(5) var rm_samp: sampler;",
        "@group(3) @binding(0) var albedo_tex: texture_2d_array<f32>;
@group(3) @binding(1) var albedo_samp: sampler;
@group(3) @binding(2) var normal_tex: texture_2d_array<f32>;
@group(3) @binding(3) var normal_samp: sampler;
@group(3) @binding(4) var rm_tex: texture_2d_array<f32>;
@group(3) @binding(5) var rm_samp: sampler;

fn sample_udim_layer(tex: texture_2d_array<f32>, samp: sampler, uv: vec2<f32>) -> vec4<f32> {
    let tile_u = clamp(i32(floor(uv.x)), 0, 9);
    let tile_v = clamp(i32(floor(uv.y)), 0, 9);
    let layer = tile_v * 10 + tile_u;
    return textureSample(tex, samp, fract(uv), layer);
}",
    );
    wgsl = wgsl
        .replace(
            "textureSample(normal_tex, normal_samp, in.uv)",
            "sample_udim_layer(normal_tex, normal_samp, in.uv)",
        )
        .replace(
            "textureSample(albedo_tex, albedo_samp, in.uv)",
            "sample_udim_layer(albedo_tex, albedo_samp, in.uv)",
        )
        .replace(
            "textureSample(rm_tex, rm_samp, in.uv)",
            "sample_udim_layer(rm_tex, rm_samp, in.uv)",
        )
        .replace(
            "textureSampleLevel(albedo_tex, albedo_samp, matcap_uv, 0.0)",
            "textureSampleLevel(albedo_tex, albedo_samp, matcap_uv, 0, 0.0)",
        );
    wgsl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mesh_shader_has_studio_ibl_and_pbr_helpers() {
        assert!(MESH_SHADER.contains("fn sample_studio_env("));
        assert!(MESH_SHADER.contains("fn eval_pbr_ibl("));
        assert!(MESH_SHADER.contains("fn eval_pbr_direct("));
        assert!(MESH_SHADER.contains("fn compute_selection_rim("));
        assert!(MESH_SHADER.contains("fn vs_main("));
        assert!(MESH_SHADER.contains("fn fs_main("));
    }

    #[test]
    fn test_build_udim_mesh_shader_binds_texture_2d_array() {
        let wgsl = build_udim_mesh_shader();
        assert!(wgsl.contains("var albedo_tex: texture_2d_array<f32>;"));
        assert!(wgsl.contains("var normal_tex: texture_2d_array<f32>;"));
        assert!(wgsl.contains("var rm_tex: texture_2d_array<f32>;"));
        assert!(wgsl.contains("sample_udim_layer(albedo_tex, albedo_samp, in.uv)"));
        assert!(wgsl.contains("sample_udim_layer(normal_tex, normal_samp, in.uv)"));
        assert!(wgsl.contains("sample_udim_layer(rm_tex, rm_samp, in.uv)"));
    }
}
