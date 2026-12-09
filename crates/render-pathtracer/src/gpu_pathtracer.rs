use crate::bvh::BvhNode;
use crate::material::Material;
use crate::scene::PathTracerScene;
use core_math::{Vec2, Vec3};

/// GPU-aligned 32-byte Bounding Volume Hierarchy (BVH) node for compute shader traversal.
/// Leaf nodes have bit 31 (`0x80000000`) set in `right_child_or_prim` (lower bits = triangle count),
/// and `left_child` stores the start offset into `triangles`.
/// Inner nodes store child node indices in `left_child` and `right_child_or_prim`.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuBvhNode {
    pub aabb_min: [f32; 3],
    pub left_child: u32,
    pub aabb_max: [f32; 3],
    pub right_child_or_prim: u32,
}

/// GPU-aligned triangle structure for hardware-accelerated intersection with smooth vertex normals.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuTriangle {
    pub v0: [f32; 3],
    pub pad0: f32,
    pub v1: [f32; 3],
    pub pad1: f32,
    pub v2: [f32; 3],
    pub material_id: u32,
    pub n0: [f32; 3],
    pub pad2: f32,
    pub n1: [f32; 3],
    pub pad3: f32,
    pub n2: [f32; 3],
    pub pad4: f32,
}

/// GPU-aligned PBR Material definition with Clearcoat, Sheen, and Subsurface Scattering lobes.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuMaterial {
    pub albedo: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: f32,
    pub transmission: f32,
    pub ior: f32,
    pub clearcoat: f32,
    pub sheen: f32,
    pub subsurface: f32,
    pub subsurface_radius: f32,
}

/// GPU-aligned Light definition for compute path tracing (Directional, Point, Spot, Rect Area).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuPtLight {
    /// `xyz` = position / dir-to-light / area corner; `w` = type (`0` Dir, `1` Point, `2` Spot, `3` Area).
    pub pos_or_dir: [f32; 4],
    /// `rgb` = linear color, `w` = intensity.
    pub color_intensity: [f32; 4],
    /// `xyz` = spot direction or area `edge_u`; `w` = `cos_inner` (Spot) or `area` (Area).
    pub dir_or_edge_u: [f32; 4],
    /// `xyz` = area `edge_v` or `[range, cos_outer, 0.0]` (Spot); `w` = `range` (Point).
    pub edge_v_and_params: [f32; 4],
}

/// GPU Camera + Scene Environment uniform buffer
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuCameraUniform {
    pub origin: [f32; 3],
    pub fov_rad: f32,
    pub forward: [f32; 3],
    pub aspect: f32,
    pub up: [f32; 3],
    pub frame_idx: u32,
    pub right: [f32; 3],
    pub sample_seed: u32,
    pub sky_top: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_ground: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub light_count: u32,
    pub aperture_radius: f32,
    pub focal_distance: f32,
    pub emissive_tri_count: u32,
}

impl GpuCameraUniform {
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        bytemuck::bytes_of(self)
    }
}

/// WebGPU Compute Shader for multi-bounce Monte Carlo progressive path tracing with BVH traversal,
/// Cook-Torrance GGX PBR, NEE shadow rays, and indirect firefly clamping.
pub const GPU_PATHTRACER_WGSL: &str = r#"
struct CameraUniform {
    origin: vec3<f32>,
    fov_rad: f32,
    forward: vec3<f32>,
    aspect: f32,
    up: vec3<f32>,
    frame_idx: u32,
    right: vec3<f32>,
    sample_seed: u32,
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    sky_ground: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    light_count: u32,
    aperture_radius: f32,
    focal_distance: f32,
    emissive_tri_count: u32,
};

struct PtLight {
    pos_or_dir: vec4<f32>,
    color_intensity: vec4<f32>,
    dir_or_edge_u: vec4<f32>,
    edge_v_and_params: vec4<f32>,
};

struct BvhNode {
    aabb_min: vec3<f32>,
    left_child: u32,
    aabb_max: vec3<f32>,
    right_child_or_prim: u32,
};

struct Triangle {
    v0: vec3<f32>,
    pad0: f32,
    v1: vec3<f32>,
    pad1: f32,
    v2: vec3<f32>,
    material_id: u32,
    n0: vec3<f32>,
    pad2: f32,
    n1: vec3<f32>,
    pad3: f32,
    n2: vec3<f32>,
    pad4: f32,
};

struct Material {
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
    emissive: f32,
    transmission: f32,
    ior: f32,
    clearcoat: f32,
    sheen: f32,
    subsurface: f32,
    subsurface_radius: f32,
};

struct HitInfo {
    t: f32,
    mat_id: u32,
    normal: vec3<f32>,
};

@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(0) @binding(1) var<storage, read> bvh_nodes: array<BvhNode>;
@group(0) @binding(2) var<storage, read> triangles: array<Triangle>;
@group(0) @binding(3) var<storage, read> materials: array<Material>;
@group(0) @binding(4) var accumulation_tex: texture_storage_2d<rgba32float, read_write>;
@group(0) @binding(5) var<storage, read> lights: array<PtLight>;
@group(0) @binding(6) var<storage, read> emissive_tris: array<u32>;

fn pcg_next(state: ptr<function, u32>) -> f32 {
    let s = *state * 747796405u + 2891336453u;
    *state = s;
    let word = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32((word >> 22u) ^ word) / 4294967296.0;
}

fn intersect_aabb(orig: vec3<f32>, inv_dir: vec3<f32>, bmin: vec3<f32>, bmax: vec3<f32>, t_max: f32) -> bool {
    let t0 = (bmin - orig) * inv_dir;
    let t1 = (bmax - orig) * inv_dir;
    let tmin = max(max(min(t0.x, t1.x), min(t0.y, t1.y)), max(min(t0.z, t1.z), 0.0001));
    let tmax = min(min(max(t0.x, t1.x), max(t0.y, t1.y)), min(max(t0.z, t1.z), t_max));
    return tmax >= tmin;
}

fn intersect_triangle(orig: vec3<f32>, dir: vec3<f32>, tri: Triangle) -> vec3<f32> {
    let edge1 = tri.v1 - tri.v0;
    let edge2 = tri.v2 - tri.v0;
    let pvec = cross(dir, edge2);
    let det = dot(edge1, pvec);
    if (abs(det) < 1e-7) { return vec3<f32>(-1.0, 0.0, 0.0); }
    let inv_det = 1.0 / det;
    let tvec = orig - tri.v0;
    let u = dot(tvec, pvec) * inv_det;
    if (u < 0.0 || u > 1.0) { return vec3<f32>(-1.0, 0.0, 0.0); }
    let qvec = cross(tvec, edge1);
    let v = dot(dir, qvec) * inv_det;
    if (v < 0.0 || u + v > 1.0) { return vec3<f32>(-1.0, 0.0, 0.0); }
    let t = dot(edge2, qvec) * inv_det;
    if (t > 0.001) { return vec3<f32>(t, u, v); }
    return vec3<f32>(-1.0, 0.0, 0.0);
}

fn trace_bvh(orig: vec3<f32>, dir: vec3<f32>, max_t: f32) -> HitInfo {
    var hit = HitInfo(max_t, 0u, vec3<f32>(0.0, 1.0, 0.0));
    let inv_dir = 1.0 / select(dir, vec3<f32>(1e-6), abs(dir) < vec3<f32>(1e-6));
    var stack: array<u32, 32>;
    var sp = 0u;
    if (arrayLength(&bvh_nodes) == 0u) {
        return hit;
    }
    stack[0] = 0u;
    sp = 1u;

    while (sp > 0u) {
        sp -= 1u;
        let node = bvh_nodes[stack[sp]];
        if (!intersect_aabb(orig, inv_dir, node.aabb_min, node.aabb_max, hit.t)) {
            continue;
        }
        if ((node.right_child_or_prim & 0x80000000u) != 0u) {
            let count = node.right_child_or_prim & 0x7FFFFFFFu;
            let start = node.left_child;
            for (var i = 0u; i < count; i += 1u) {
                let tri = triangles[start + i];
                let res = intersect_triangle(orig, dir, tri);
                if (res.x > 0.0 && res.x < hit.t) {
                    hit.t = res.x;
                    hit.mat_id = tri.material_id;
                    let w = 1.0 - res.y - res.z;
                    hit.normal = normalize(tri.n0 * w + tri.n1 * res.y + tri.n2 * res.z);
                }
            }
        } else if (sp + 2u < 32u) {
            stack[sp] = node.left_child;
            stack[sp + 1u] = node.right_child_or_prim;
            sp += 2u;
        }
    }
    return hit;
}

fn sample_hemisphere_cosine(n: vec3<f32>, u1: f32, u2: f32) -> vec3<f32> {
    let phi = 6.2831853 * u1;
    let r = sqrt(u2);
    let local = vec3<f32>(r * cos(phi), r * sin(phi), sqrt(max(0.0, 1.0 - u2)));
    let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.99);
    let t = normalize(cross(up, n));
    let b = cross(n, t);
    return normalize(t * local.x + b * local.y + n * local.z);
}

fn geometry_smith_g1(n_dot_x: f32, alpha: f32) -> f32 {
    let cos_t = clamp(n_dot_x, 1e-4, 1.0);
    let a2 = alpha * alpha;
    let tan2 = (1.0 - cos_t * cos_t) / (cos_t * cos_t);
    return 2.0 / (1.0 + sqrt(1.0 + a2 * tan2));
}

fn sample_ggx_vndf(wo: vec3<f32>, n: vec3<f32>, rough: f32, u1: f32, u2: f32) -> vec3<f32> {
    let alpha = clamp(rough * rough, 0.002, 1.0);
    let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.99);
    let t = normalize(cross(up, n));
    let b = cross(n, t);
    let ve = vec3<f32>(dot(wo, t), dot(wo, b), max(dot(wo, n), 1e-4));
    let vh = normalize(vec3<f32>(alpha * ve.x, alpha * ve.y, ve.z));
    let lensq = vh.x * vh.x + vh.y * vh.y;
    let t1 = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-vh.y, vh.x, 0.0) / sqrt(lensq), lensq > 1e-7);
    let t2 = cross(vh, t1);
    let r = sqrt(clamp(u1, 0.0, 0.99999));
    let phi = 6.2831853 * u2;
    let p1 = r * cos(phi);
    var p2 = r * sin(phi);
    let s = 0.5 * (1.0 + vh.z);
    p2 = (1.0 - s) * sqrt(max(0.0, 1.0 - p1 * p1)) + s * p2;
    let nh = t1 * p1 + t2 * p2 + vh * sqrt(max(0.0, 1.0 - p1 * p1 - p2 * p2));
    let ne = normalize(vec3<f32>(alpha * nh.x, alpha * nh.y, max(0.0, nh.z)));
    return normalize(t * ne.x + b * ne.y + n * ne.z);
}

fn eval_ggx_direct(
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    rough: f32,
    clearcoat: f32,
    sheen: f32,
) -> vec3<f32> {
    let n_dot_l = max(dot(n, l), 0.0);
    let n_dot_v = max(dot(n, v), 1e-4);
    let h = normalize(v + l);
    let n_dot_h = max(dot(n, h), 0.0);
    let v_dot_h = max(dot(v, h), 0.0);
    let a = rough * rough;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    let ndf = a2 / max(3.14159265 * denom * denom, 1e-6);
    let r1 = rough + 1.0;
    let k = (r1 * r1) / 8.0;
    let g = (n_dot_v / (n_dot_v * (1.0 - k) + k)) * (n_dot_l / (n_dot_l * (1.0 - k) + k));
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let f = f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - v_dot_h, 0.0, 1.0), 5.0);
    let k_d = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    let spec = (ndf * g * f) / max(4.0 * n_dot_v * n_dot_l, 1e-4);

    // Clearcoat micro-lobe (IOR 1.5, roughness 0.08)
    var coat_spec = 0.0;
    if (clearcoat > 0.001) {
        let ca2 = 0.08 * 0.08 * 0.08 * 0.08;
        let cd = n_dot_h * n_dot_h * (ca2 - 1.0) + 1.0;
        let c_ndf = ca2 / max(3.14159265 * cd * cd, 1e-6);
        let ck = (1.08 * 1.08) / 8.0;
        let cg = (n_dot_v / (n_dot_v * (1.0 - ck) + ck)) * (n_dot_l / (n_dot_l * (1.0 - ck) + ck));
        let cf = 0.04 + 0.96 * pow(clamp(1.0 - v_dot_h, 0.0, 1.0), 5.0);
        coat_spec = ((c_ndf * cg * cf) / max(4.0 * n_dot_v * n_dot_l, 1e-4)) * clearcoat;
    }

    // Retroreflective grazing sheen lobe
    var sheen_col = vec3<f32>(0.0);
    if (sheen > 0.001) {
        let grazing = pow(clamp(1.0 - v_dot_h, 0.0, 1.0), 5.0);
        sheen_col = mix(albedo, vec3<f32>(1.0), 0.5) * (sheen * grazing * 0.5 / 3.14159265);
    }

    return (k_d * albedo / 3.14159265 + spec + vec3<f32>(coat_spec) + sheen_col) * n_dot_l;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let dims = textureDimensions(accumulation_tex);
    if (id.x >= dims.x || id.y >= dims.y) { return; }

    var rng = id.x * 1973u + id.y * 9277u + camera.frame_idx * 26699u + camera.sample_seed * 17389u + 1u;
    let jx = pcg_next(&rng) - 0.5;
    let jy = pcg_next(&rng) - 0.5;
    let uv = (vec2<f32>(id.xy) + vec2<f32>(0.5 + jx, 0.5 + jy)) / vec2<f32>(dims);
    let ndc = (uv * 2.0 - 1.0) * vec2<f32>(camera.aspect, -1.0);
    let half_fov = tan(camera.fov_rad * 0.5);

    var ray_orig = camera.origin;
    var ray_dir = normalize(camera.forward + camera.right * (ndc.x * half_fov) + camera.up * (ndc.y * half_fov));
    if (camera.aperture_radius > 1e-4) {
        let lens_r = sqrt(pcg_next(&rng)) * camera.aperture_radius;
        let lens_a = 6.2831853 * pcg_next(&rng);
        let lens_off = camera.right * (cos(lens_a) * lens_r) + camera.up * (sin(lens_a) * lens_r);
        let focal_pt = camera.origin + ray_dir * max(camera.focal_distance, 0.2);
        ray_orig = camera.origin + lens_off;
        ray_dir = normalize(focal_pt - ray_orig);
    }
    var throughput = vec3<f32>(1.0);
    var radiance = vec3<f32>(0.0);
    let sun_dir = normalize(camera.sun_dir.xyz);
    let sun_rad = camera.sun_color.rgb * camera.sun_dir.w;

    for (var bounce = 0u; bounce < 6u; bounce += 1u) {
        let hit = trace_bvh(ray_orig, ray_dir, 1e20);
        if (hit.t >= 1e19) {
            let y = clamp(ray_dir.y, -1.0, 1.0);
            let sky = select(
                mix(camera.sky_horizon.rgb, camera.sky_ground.rgb, clamp(-y, 0.0, 1.0)),
                mix(camera.sky_horizon.rgb, camera.sky_top.rgb, pow(y, 0.6)),
                y >= 0.0,
            );
            let contrib = throughput * sky;
            radiance += select(contrib, min(contrib, vec3<f32>(10.0)), bounce > 0u);
            break;
        }

        let mat = materials[min(hit.mat_id, arrayLength(&materials) - 1u)];
        let hit_pos = ray_orig + ray_dir * hit.t;
        let front_face = dot(hit.normal, -ray_dir) > 0.0;
        let n = select(-hit.normal, hit.normal, front_face);
        let v = -ray_dir;

        if (mat.emissive > 0.0) {
            let em = throughput * mat.albedo * mat.emissive;
            radiance += select(em, min(em, vec3<f32>(10.0)), bounce > 0u);
            break;
        }

        // Dielectric transmission / glass lobe
        if (mat.transmission > 0.05 && pcg_next(&rng) < mat.transmission) {
            let eta = select(mat.ior, 1.0 / max(mat.ior, 1.01), front_face);
            let cos_t = min(dot(-ray_dir, n), 1.0);
            let sin_t = sqrt(max(0.0, 1.0 - cos_t * cos_t));
            let r0 = pow((1.0 - eta) / (1.0 + eta), 2.0);
            let schlick = r0 + (1.0 - r0) * pow(1.0 - cos_t, 5.0);
            let tir = eta * sin_t > 1.0;
            let next_dir = select(
                refract(ray_dir, n, eta),
                reflect(ray_dir, n),
                tir || schlick > pcg_next(&rng),
            );
            ray_dir = normalize(next_dir + sample_hemisphere_cosine(n, pcg_next(&rng), pcg_next(&rng)) * (mat.roughness * 0.25));
            ray_orig = hit_pos + ray_dir * 0.002;
            // Beer-Lambert volumetric absorption on interior exit segment
            if (!front_face) {
                let sigma_a = max(vec3<f32>(1.0) - mat.albedo, vec3<f32>(0.02)) * 1.8;
                throughput *= exp(-sigma_a * min(hit.t, 20.0));
            }
            continue;
        }

        // Subsurface Scattering (Random-walk / wrap-diffuse + Beer-Lambert volume attenuation)
        if (mat.subsurface > 0.05 && pcg_next(&rng) < mat.subsurface) {
            let walk_dist = max(mat.subsurface_radius, 0.02) * (0.25 + 1.5 * pcg_next(&rng));
            let sigma_sss = max(vec3<f32>(1.0) - mat.albedo, vec3<f32>(0.04)) / max(mat.subsurface_radius, 0.02);
            throughput *= exp(-sigma_sss * walk_dist * 0.35) * mat.albedo;
            ray_orig = hit_pos + n * 0.002;
            ray_dir = sample_hemisphere_cosine(n, pcg_next(&rng), pcg_next(&rng));
            continue;
        }

        // Multi-Light NEE (Directional, Point, Spot, Rect Area) with Fallback Sun Disk
        if (camera.light_count > 0u) {
            for (var li = 0u; li < camera.light_count; li = li + 1u) {
                let lt = lights[li];
                let ltype = lt.pos_or_dir.w;
                if (ltype < 0.5) {
                    let jitter_l = normalize(lt.pos_or_dir.xyz + (vec3<f32>(pcg_next(&rng), pcg_next(&rng), pcg_next(&rng)) - 0.5) * 0.035);
                    if (dot(n, jitter_l) > 0.0) {
                        let sh = trace_bvh(hit_pos + n * 0.002, jitter_l, 1e19);
                        if (sh.t >= 1e19) {
                            let bsdf = eval_ggx_direct(n, v, jitter_l, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * 3.14159265);
                            radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                        }
                    }
                } else if (ltype < 1.5) {
                    let to_l = lt.pos_or_dir.xyz - hit_pos;
                    let d2 = dot(to_l, to_l);
                    let d = sqrt(d2);
                    let l_dir = to_l / max(d, 1e-4);
                    let range = max(lt.edge_v_and_params.w, 1e-3);
                    if (dot(n, l_dir) > 0.0 && d < range) {
                        let sh = trace_bvh(hit_pos + n * 0.002, l_dir, d - 0.002);
                        if (sh.t >= d - 0.002) {
                            let ratio = clamp(d / range, 0.0, 1.0);
                            let win = max(1.0 - ratio * ratio * ratio * ratio, 0.0);
                            let att = (win * win) / (d2 + 1.0);
                            let bsdf = eval_ggx_direct(n, v, l_dir, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * 3.14159265 * att);
                            radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                        }
                    }
                } else if (ltype < 2.5) {
                    let to_l = lt.pos_or_dir.xyz - hit_pos;
                    let d2 = dot(to_l, to_l);
                    let d = sqrt(d2);
                    let l_dir = to_l / max(d, 1e-4);
                    let range = max(lt.edge_v_and_params.x, 1e-3);
                    let cos_outer = lt.edge_v_and_params.y;
                    let cos_inner = lt.dir_or_edge_u.w;
                    let cos_cone = dot(-l_dir, normalize(lt.dir_or_edge_u.xyz));
                    if (dot(n, l_dir) > 0.0 && d < range && cos_cone > cos_outer) {
                        let sh = trace_bvh(hit_pos + n * 0.002, l_dir, d - 0.002);
                        if (sh.t >= d - 0.002) {
                            let cone_t = clamp((cos_cone - cos_outer) / max(cos_inner - cos_outer, 1e-4), 0.0, 1.0);
                            let cone_falloff = cone_t * cone_t * (3.0 - 2.0 * cone_t);
                            let ratio = clamp(d / range, 0.0, 1.0);
                            let win = max(1.0 - ratio * ratio * ratio * ratio, 0.0);
                            let att = (win * win * cone_falloff) / (d2 + 1.0);
                            let bsdf = eval_ggx_direct(n, v, l_dir, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * 3.14159265 * att);
                            radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                        }
                    }
                } else {
                    let area_pos = lt.pos_or_dir.xyz + lt.dir_or_edge_u.xyz * pcg_next(&rng) + lt.edge_v_and_params.xyz * pcg_next(&rng);
                    let to_l = area_pos - hit_pos;
                    let d2 = dot(to_l, to_l);
                    let d = sqrt(d2);
                    let l_dir = to_l / max(d, 1e-4);
                    let area_n = normalize(cross(lt.dir_or_edge_u.xyz, lt.edge_v_and_params.xyz));
                    let cos_l = dot(-l_dir, area_n);
                    if (dot(n, l_dir) > 0.0 && cos_l > 0.0) {
                        let sh = trace_bvh(hit_pos + n * 0.002, l_dir, d - 0.002);
                        if (sh.t >= d - 0.002) {
                            let area = lt.dir_or_edge_u.w;
                            let bsdf = eval_ggx_direct(n, v, l_dir, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * area * cos_l / max(d2, 1e-4));
                            radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                        }
                    }
                }
            }
        } else {
            let jitter_sun = normalize(sun_dir + (vec3<f32>(pcg_next(&rng), pcg_next(&rng), pcg_next(&rng)) - 0.5) * 0.045);
            if (dot(n, jitter_sun) > 0.0) {
                let sh = trace_bvh(hit_pos + n * 0.002, jitter_sun, 1e19);
                if (sh.t >= 1e19) {
                    let bsdf = eval_ggx_direct(n, v, jitter_sun, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                    let direct = throughput * bsdf * sun_rad;
                    radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                }
            }
        }

        // Emissive Mesh NEE (Direct Area-Light Triangle Sampling)
        if (camera.emissive_tri_count > 0u) {
            let e_idx = min(u32(pcg_next(&rng) * f32(camera.emissive_tri_count)), camera.emissive_tri_count - 1u);
            let e_tri = triangles[emissive_tris[e_idx]];
            let r1 = sqrt(pcg_next(&rng));
            let r2 = pcg_next(&rng);
            let bu = 1.0 - r1;
            let bv = r2 * r1;
            let bw = 1.0 - bu - bv;
            let e_pos = e_tri.v0 * bu + e_tri.v1 * bv + e_tri.v2 * bw;
            let e_to = e_pos - hit_pos;
            let e_d2 = dot(e_to, e_to);
            let e_d = sqrt(e_d2);
            let e_dir = e_to / max(e_d, 1e-4);
            let e_cos = dot(n, e_dir);
            let e_norm = normalize(e_tri.n0 * bu + e_tri.n1 * bv + e_tri.n2 * bw);
            let e_cos_l = dot(-e_dir, e_norm);
            if (e_cos > 0.0 && e_cos_l > 0.0 && e_d > 0.004) {
                let sh = trace_bvh(hit_pos + n * 0.002, e_dir, e_d - 0.003);
                if (sh.t >= e_d - 0.003) {
                    let e_mat = materials[min(e_tri.material_id, arrayLength(&materials) - 1u)];
                    let e_area = 0.5 * length(cross(e_tri.v1 - e_tri.v0, e_tri.v2 - e_tri.v0));
                    let light_pdf = e_d2 / max(e_area * e_cos_l * f32(camera.emissive_tri_count), 1e-6);
                    let bsdf = eval_ggx_direct(n, v, e_dir, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0), mat.clearcoat, mat.sheen);
                    let direct = throughput * bsdf * (e_mat.albedo * e_mat.emissive) / max(light_pdf, 1e-4);
                    radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                }
            }
        }

        // GGX VNDF Microfacet Importance Sampling + Clearcoat + Sheen Indirect Scatter
        let rough = clamp(mat.roughness, 0.04, 1.0);
        let f0 = mix(vec3<f32>(0.04), mat.albedo, mat.metallic);
        let n_dot_v = max(dot(n, v), 1e-4);
        let f_view = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - n_dot_v, 5.0);
        let coat_prob = 0.25 * clamp(mat.clearcoat, 0.0, 1.0);
        let spec_prob = clamp(max(f_view.x, max(f_view.y, f_view.z)) * (0.5 + 0.5 * mat.metallic) + 0.15 * mat.metallic, 0.08, 0.95);

        if (mat.clearcoat > 0.001 && pcg_next(&rng) < coat_prob) {
            let h = sample_ggx_vndf(v, n, 0.08, pcg_next(&rng), pcg_next(&rng));
            let l = reflect(-v, h);
            let n_dot_l = dot(n, l);
            if (n_dot_l <= 0.0) { break; }
            let v_dot_h = max(dot(v, h), 1e-4);
            let f_coat = 0.04 + 0.96 * pow(1.0 - v_dot_h, 5.0);
            let g_l = geometry_smith_g1(n_dot_l, 0.08 * 0.08);
            throughput *= (f_coat * g_l * mat.clearcoat) / max(coat_prob, 1e-4);
            ray_dir = l;
        } else if (pcg_next(&rng) < spec_prob) {
            let h = sample_ggx_vndf(v, n, rough, pcg_next(&rng), pcg_next(&rng));
            let l = reflect(-v, h);
            let n_dot_l = dot(n, l);
            if (n_dot_l <= 0.0) { break; }
            let v_dot_h = max(dot(v, h), 1e-4);
            let g_l = geometry_smith_g1(n_dot_l, clamp(rough * rough, 0.002, 1.0));
            let f_h = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - v_dot_h, 5.0);
            throughput *= (f_h * g_l) / max(spec_prob * max(1.0 - coat_prob, 1e-4), 1e-4);
            ray_dir = l;
        } else {
            let l = sample_hemisphere_cosine(n, pcg_next(&rng), pcg_next(&rng));
            let k_d = (vec3<f32>(1.0) - f_view) * (1.0 - mat.metallic);
            let sheen_boost = vec3<f32>(1.0) + mix(mat.albedo, vec3<f32>(1.0), 0.5) * (mat.sheen * pow(1.0 - n_dot_v, 5.0) * 0.5);
            throughput *= (k_d * mat.albedo * sheen_boost) / max((1.0 - spec_prob) * max(1.0 - coat_prob, 1e-4), 1e-4);
            ray_dir = l;
        }
        ray_orig = hit_pos + n * 0.002;

        if (bounce >= 2u) {
            let p_survive = clamp(max(throughput.x, max(throughput.y, throughput.z)), 0.1, 0.95);
            if (pcg_next(&rng) > p_survive) {
                break;
            }
            throughput /= p_survive;
        }
    }

    let prev = textureLoad(accumulation_tex, vec2<i32>(id.xy));
    let frame = f32(camera.frame_idx);
    let accumulated = (prev.rgb * frame + radiance) / (frame + 1.0);
    textureStore(accumulation_tex, vec2<i32>(id.xy), vec4<f32>(accumulated, 1.0));
}
"#;

/// Serializes and packs a CPU scene and flattened BVH tree into GPU-aligned buffers.
pub fn pack_scene_for_gpu(
    scene: &PathTracerScene,
) -> (Vec<GpuBvhNode>, Vec<GpuTriangle>, Vec<GpuMaterial>) {
    let mut gpu_triangles = Vec::new();
    let mut gpu_materials = Vec::new();

    for mat in &scene.materials {
        let (
            albedo_vec,
            roughness,
            metallic,
            emissive,
            transmission,
            ior,
            clearcoat,
            sheen,
            subsurface,
            subsurface_radius,
        ) = match mat {
            Material::Lambertian { albedo } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                1.0,
                0.0,
                0.0,
                0.0,
                1.5,
                0.0,
                0.0,
                0.0,
                0.0,
            ),
            Material::Metal { albedo, roughness } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                *roughness,
                1.0,
                0.0,
                0.0,
                1.5,
                0.0,
                0.0,
                0.0,
                0.0,
            ),
            Material::Dielectric { albedo, ior } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                0.05,
                0.0,
                0.0,
                1.0,
                *ior,
                0.0,
                0.0,
                0.0,
                0.0,
            ),
            Material::Emissive { radiance } => (
                *radiance,
                1.0,
                0.0,
                radiance.x.max(radiance.y).max(radiance.z),
                0.0,
                1.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ),
            Material::Principled {
                base_color,
                metallic,
                roughness,
                ior,
                transmission,
                emission,
                clearcoat,
                sheen,
                ..
            } => (
                base_color.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                *roughness,
                *metallic,
                emission.x.max(emission.y).max(emission.z),
                *transmission,
                *ior,
                *clearcoat,
                *sheen,
                0.0,
                0.0,
            ),
            Material::Subsurface {
                albedo,
                subsurface_color,
                radius,
                roughness,
                ior,
            } => {
                let sss_col = subsurface_color.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y);
                let base = albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y);
                let avg_r = ((radius.x + radius.y + radius.z) / 3.0).max(0.01);
                (
                    base.lerp(sss_col, 0.5),
                    *roughness,
                    0.0,
                    0.0,
                    0.0,
                    *ior,
                    0.0,
                    0.0,
                    0.85,
                    avg_r,
                )
            }
        };

        gpu_materials.push(GpuMaterial {
            albedo: [albedo_vec.x, albedo_vec.y, albedo_vec.z],
            roughness,
            metallic,
            emissive,
            transmission,
            ior,
            clearcoat,
            sheen,
            subsurface,
            subsurface_radius,
        });
    }

    if gpu_materials.is_empty() {
        gpu_materials.push(GpuMaterial {
            albedo: [0.7, 0.7, 0.7],
            roughness: 0.5,
            metallic: 0.0,
            emissive: 0.0,
            transmission: 0.0,
            ior: 1.5,
            clearcoat: 0.0,
            sheen: 0.0,
            subsurface: 0.0,
            subsurface_radius: 0.0,
        });
    }

    let mut gpu_nodes = Vec::new();
    flatten_bvh_node(&scene.bvh, &mut gpu_nodes, &mut gpu_triangles);
    (gpu_nodes, gpu_triangles, gpu_materials)
}

/// Collects triangle indices whose material has `emissive > 0.0` for GPU emissive mesh NEE.
#[must_use]
pub fn pack_emissive_indices_for_gpu(
    triangles: &[GpuTriangle],
    materials: &[GpuMaterial],
) -> Vec<u32> {
    let mut out = Vec::new();
    for (idx, tri) in triangles.iter().enumerate() {
        let is_emissive = materials
            .get(tri.material_id as usize)
            .is_some_and(|m| m.emissive > 0.0);
        if is_emissive {
            out.push(idx as u32);
        }
    }
    out
}

/// Packs all scene directional, point, spot, and rectangular area lights into GPU-aligned `GpuPtLight` records.
#[must_use]
pub fn pack_lights_for_gpu(scene: &PathTracerScene) -> Vec<GpuPtLight> {
    let mut out = Vec::with_capacity(
        scene.directional_lights.len()
            + scene.point_lights.len()
            + scene.spot_lights.len()
            + scene.area_lights.len(),
    );
    for dl in &scene.directional_lights {
        let d = dl.to_light.normalize_or_zero();
        out.push(GpuPtLight {
            pos_or_dir: [d.x, d.y, d.z, 0.0],
            color_intensity: [dl.color.x, dl.color.y, dl.color.z, dl.intensity],
            dir_or_edge_u: [0.0; 4],
            edge_v_and_params: [0.0; 4],
        });
    }
    for pl in &scene.point_lights {
        out.push(GpuPtLight {
            pos_or_dir: [pl.position.x, pl.position.y, pl.position.z, 1.0],
            color_intensity: [pl.color.x, pl.color.y, pl.color.z, pl.intensity],
            dir_or_edge_u: [0.0; 4],
            edge_v_and_params: [0.0, 0.0, 0.0, pl.range],
        });
    }
    for sp in &scene.spot_lights {
        let d = sp.direction.normalize_or_zero();
        out.push(GpuPtLight {
            pos_or_dir: [sp.position.x, sp.position.y, sp.position.z, 2.0],
            color_intensity: [sp.color.x, sp.color.y, sp.color.z, sp.intensity],
            dir_or_edge_u: [d.x, d.y, d.z, sp.cos_inner],
            edge_v_and_params: [sp.range, sp.cos_outer, 0.0, 0.0],
        });
    }
    for al in &scene.area_lights {
        out.push(GpuPtLight {
            pos_or_dir: [al.corner.x, al.corner.y, al.corner.z, 3.0],
            color_intensity: [al.color.x, al.color.y, al.color.z, al.intensity],
            dir_or_edge_u: [al.edge_u.x, al.edge_u.y, al.edge_u.z, al.area],
            edge_v_and_params: [al.edge_v.x, al.edge_v.y, al.edge_v.z, 0.0],
        });
    }
    out
}

fn flatten_bvh_node(
    node: &BvhNode,
    out_nodes: &mut Vec<GpuBvhNode>,
    out_tris: &mut Vec<GpuTriangle>,
) -> u32 {
    let idx = out_nodes.len() as u32;
    match node {
        BvhNode::Leaf { aabb, triangles } => {
            let start = out_tris.len() as u32;
            for tri in triangles {
                let n0 = tri.n0.normalize_or_zero();
                let n1 = tri.n1.normalize_or_zero();
                let n2 = tri.n2.normalize_or_zero();
                out_tris.push(GpuTriangle {
                    v0: [tri.v0.x, tri.v0.y, tri.v0.z],
                    pad0: 0.0,
                    v1: [tri.v1.x, tri.v1.y, tri.v1.z],
                    pad1: 0.0,
                    v2: [tri.v2.x, tri.v2.y, tri.v2.z],
                    material_id: tri.material_id as u32,
                    n0: [n0.x, n0.y, n0.z],
                    pad2: 0.0,
                    n1: [n1.x, n1.y, n1.z],
                    pad3: 0.0,
                    n2: [n2.x, n2.y, n2.z],
                    pad4: 0.0,
                });
            }
            out_nodes.push(GpuBvhNode {
                aabb_min: [aabb.min.x, aabb.min.y, aabb.min.z],
                left_child: start,
                aabb_max: [aabb.max.x, aabb.max.y, aabb.max.z],
                right_child_or_prim: 0x8000_0000 | (triangles.len() as u32),
            });
        }
        BvhNode::Inner { aabb, left, right } => {
            out_nodes.push(GpuBvhNode {
                aabb_min: [aabb.min.x, aabb.min.y, aabb.min.z],
                left_child: 0,
                aabb_max: [aabb.max.x, aabb.max.y, aabb.max.z],
                right_child_or_prim: 0,
            });
            let left_idx = flatten_bvh_node(left, out_nodes, out_tris);
            let right_idx = flatten_bvh_node(right, out_nodes, out_tris);
            out_nodes[idx as usize].left_child = left_idx;
            out_nodes[idx as usize].right_child_or_prim = right_idx;
        }
    }
    idx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bvh::Triangle;

    #[test]
    fn test_gpu_bvh_node_packing() {
        assert_eq!(std::mem::size_of::<GpuBvhNode>(), 32);
        let node = GpuBvhNode {
            aabb_min: [-1.0, -1.0, -1.0],
            left_child: 1,
            aabb_max: [1.0, 1.0, 1.0],
            right_child_or_prim: 2,
        };
        assert_eq!(node.left_child, 1);
    }

    #[test]
    fn test_gpu_triangle_packing() {
        assert_eq!(std::mem::size_of::<GpuTriangle>(), 96);
        assert_eq!(std::mem::size_of::<GpuMaterial>(), 48);
        assert_eq!(std::mem::size_of::<GpuPtLight>(), 64);
        let tri = GpuTriangle {
            v0: [0.0, 0.0, 0.0],
            pad0: 0.0,
            v1: [1.0, 0.0, 0.0],
            pad1: 0.0,
            v2: [0.0, 1.0, 0.0],
            material_id: 0,
            n0: [0.0, 0.0, 1.0],
            pad2: 0.0,
            n1: [0.0, 0.0, 1.0],
            pad3: 0.0,
            n2: [0.0, 0.0, 1.0],
            pad4: 0.0,
        };
        assert_eq!(tri.material_id, 0);
    }

    #[test]
    fn test_gpu_pathtracer_wgsl_embedded() {
        assert!(GPU_PATHTRACER_WGSL.contains("@compute"));
        assert!(GPU_PATHTRACER_WGSL.contains("intersect_triangle"));
        assert!(GPU_PATHTRACER_WGSL.contains("trace_bvh"));
        assert!(GPU_PATHTRACER_WGSL.contains("sample_ggx_vndf"));
        assert!(GPU_PATHTRACER_WGSL.contains("emissive_tris"));
        assert!(GPU_PATHTRACER_WGSL.contains("eval_ggx_direct"));
        assert!(GPU_PATHTRACER_WGSL.contains("refract("));
        assert!(GPU_PATHTRACER_WGSL.contains("accumulation_tex"));
    }

    #[test]
    fn test_pack_lights_for_gpu_encodes_all_four_light_types() {
        let mut scene = PathTracerScene::new(Vec::new(), Vec::new());
        scene.directional_lights.push(crate::scene::DirectionalLightSource {
            to_light: Vec3::Y,
            color: Vec3::ONE,
            intensity: 2.0,
        });
        scene.point_lights.push(crate::scene::PointLightSource {
            position: Vec3::new(1.0, 2.0, 3.0),
            color: Vec3::ONE,
            intensity: 4.0,
            range: 15.0,
        });
        scene.spot_lights.push(crate::scene::SpotLightSource {
            position: Vec3::new(0.0, 5.0, 0.0),
            direction: -Vec3::Y,
            color: Vec3::ONE,
            intensity: 6.0,
            range: 20.0,
            cos_inner: 0.9,
            cos_outer: 0.7,
        });
        scene.area_lights.push(crate::scene::AreaLightSource {
            corner: Vec3::new(-1.0, 4.0, -1.0),
            edge_u: Vec3::new(2.0, 0.0, 0.0),
            edge_v: Vec3::new(0.0, 0.0, 2.0),
            normal: -Vec3::Y,
            area: 4.0,
            color: Vec3::ONE,
            intensity: 3.0,
        });

        let packed = pack_lights_for_gpu(&scene);
        assert_eq!(packed.len(), 4);
        assert_eq!(packed[0].pos_or_dir[3], 0.0);
        assert_eq!(packed[1].pos_or_dir[3], 1.0);
        assert_eq!(packed[2].pos_or_dir[3], 2.0);
        assert!((packed[2].dir_or_edge_u[3] - 0.9).abs() < 1e-6);
        assert!((packed[2].edge_v_and_params[1] - 0.7).abs() < 1e-6);
        assert_eq!(packed[3].pos_or_dir[3], 3.0);
        assert!((packed[3].dir_or_edge_u[3] - 4.0).abs() < 1e-6);
    }

    #[test]
    fn test_pack_emissive_indices_for_gpu_filters_emissive_triangles() {
        let mut scene = PathTracerScene::new(
            vec![
                Triangle::new(
                    Vec3::ZERO,
                    Vec3::X,
                    Vec3::Y,
                    Vec3::Z,
                    Vec3::Z,
                    Vec3::Z,
                    Vec2::ZERO,
                    Vec2::X,
                    Vec2::Y,
                    0,
                ),
                Triangle::new(
                    Vec3::ZERO,
                    Vec3::X,
                    Vec3::Z,
                    Vec3::Y,
                    Vec3::Y,
                    Vec3::Y,
                    Vec2::ZERO,
                    Vec2::X,
                    Vec2::Y,
                    1,
                ),
            ],
            vec![
                Material::principled(Vec3::ONE, 0.0, 0.5, 1.5, 0.0, Vec3::ZERO),
                Material::Emissive {
                    radiance: Vec3::splat(5.0),
                },
            ],
        );
        scene.directional_lights.clear();
        let (_nodes, tris, mats) = pack_scene_for_gpu(&scene);
        let emissive = pack_emissive_indices_for_gpu(&tris, &mats);
        assert_eq!(emissive.len(), 1);
        assert_eq!(tris[emissive[0] as usize].material_id, 1);
    }

    #[test]
    fn test_pack_scene_encodes_subsurface_material_lobe() {
        let mut scene = PathTracerScene::new(
            vec![Triangle::new(
                Vec3::ZERO,
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::Z,
                Vec3::Z,
                Vec2::ZERO,
                Vec2::X,
                Vec2::Y,
                0,
            )],
            vec![Material::subsurface(
                Vec3::new(0.9, 0.7, 0.6),
                Vec3::new(0.8, 0.25, 0.15),
                Vec3::new(0.06, 0.03, 0.03),
                0.35,
                1.4,
            )],
        );
        scene.directional_lights.clear();
        let (_nodes, _tris, mats) = pack_scene_for_gpu(&scene);
        assert_eq!(mats.len(), 1);
        assert!(mats[0].subsurface > 0.5);
        assert!((mats[0].subsurface_radius - 0.04).abs() < 1e-4);
    }

    #[test]
    fn test_pack_scene_flattens_bvh_nodes_and_triangles() {
        let tris = (0..12)
            .map(|i| {
                let x = i as f32 * 2.0;
                Triangle::new(
                    Vec3::new(x, 0.0, 0.0),
                    Vec3::new(x + 1.0, 0.0, 0.0),
                    Vec3::new(x, 1.0, 0.0),
                    Vec3::Z,
                    Vec3::Z,
                    Vec3::Z,
                    Vec2::ZERO,
                    Vec2::ZERO,
                    Vec2::ZERO,
                    0,
                )
            })
            .collect();
        let scene = PathTracerScene::new(tris, vec![Material::lambertian(Vec3::ONE)]);
        let (nodes, gpu_tris, gpu_mats) = pack_scene_for_gpu(&scene);
        assert!(nodes.len() > 1, "Expected multi-node flattened BVH");
        assert_eq!(gpu_tris.len(), 12);
        assert_eq!(gpu_mats.len(), 1);
    }
}
