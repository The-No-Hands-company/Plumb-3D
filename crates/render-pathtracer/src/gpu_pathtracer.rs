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

/// GPU-aligned triangle structure for hardware-accelerated intersection
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuTriangle {
    pub v0: [f32; 3],
    pub pad0: f32,
    pub v1: [f32; 3],
    pub pad1: f32,
    pub v2: [f32; 3],
    pub material_id: u32,
    pub normal: [f32; 3],
    pub pad2: f32,
}

/// GPU-aligned PBR Material definition
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuMaterial {
    pub albedo: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: f32,
    pub transmission: f32,
    pub ior: f32,
}

/// GPU-aligned Light definition for compute path tracing (Directional + Point lights).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuPtLight {
    /// `xyz` = position (Point) or direction-to-light (Directional); `w` = type (`0.0` = Dir, `1.0` = Point).
    pub pos_or_dir: [f32; 4],
    /// `rgb` = linear color, `w` = intensity.
    pub color_intensity: [f32; 4],
    /// `x` = range (Point), `yzw` = padding.
    pub params: [f32; 4],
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
    pub pad2: u32,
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
    pad2: u32,
};

struct PtLight {
    pos_or_dir: vec4<f32>,
    color_intensity: vec4<f32>,
    params: vec4<f32>,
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
    normal: vec3<f32>,
    pad2: f32,
};

struct Material {
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
    emissive: f32,
    transmission: f32,
    ior: f32,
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

fn intersect_triangle(orig: vec3<f32>, dir: vec3<f32>, tri: Triangle) -> f32 {
    let edge1 = tri.v1 - tri.v0;
    let edge2 = tri.v2 - tri.v0;
    let pvec = cross(dir, edge2);
    let det = dot(edge1, pvec);
    if (abs(det) < 1e-7) { return -1.0; }
    let inv_det = 1.0 / det;
    let tvec = orig - tri.v0;
    let u = dot(tvec, pvec) * inv_det;
    if (u < 0.0 || u > 1.0) { return -1.0; }
    let qvec = cross(tvec, edge1);
    let v = dot(dir, qvec) * inv_det;
    if (v < 0.0 || u + v > 1.0) { return -1.0; }
    let t = dot(edge2, qvec) * inv_det;
    return select(-1.0, t, t > 0.001);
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
                let t = intersect_triangle(orig, dir, tri);
                if (t > 0.0 && t < hit.t) {
                    hit.t = t;
                    hit.mat_id = tri.material_id;
                    hit.normal = normalize(tri.normal);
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

fn sample_ggx_halfvector(n: vec3<f32>, rough: f32, u1: f32, u2: f32) -> vec3<f32> {
    let a = max(rough * rough, 0.002);
    let a2 = a * a;
    let phi = 6.2831853 * u1;
    let cos_theta = sqrt((1.0 - u2) / max(1.0 + (a2 - 1.0) * u2, 1e-6));
    let sin_theta = sqrt(max(0.0, 1.0 - cos_theta * cos_theta));
    let local_h = vec3<f32>(sin_theta * cos(phi), sin_theta * sin(phi), cos_theta);
    let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.99);
    let t = normalize(cross(up, n));
    let b = cross(n, t);
    return normalize(t * local_h.x + b * local_h.y + n * local_h.z);
}

fn eval_ggx_direct(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, albedo: vec3<f32>, metallic: f32, rough: f32) -> vec3<f32> {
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
    return (k_d * albedo / 3.14159265 + spec) * n_dot_l;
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

    for (var bounce = 0u; bounce < 4u; bounce += 1u) {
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

        // Multi-Light NEE (Scene Directional & Point lights) with Fallback Sun Disk
        if (camera.light_count > 0u) {
            for (var li = 0u; li < camera.light_count; li = li + 1u) {
                let lt = lights[li];
                if (lt.pos_or_dir.w < 0.5) {
                    let jitter_l = normalize(lt.pos_or_dir.xyz + (vec3<f32>(pcg_next(&rng), pcg_next(&rng), pcg_next(&rng)) - 0.5) * 0.035);
                    if (dot(n, jitter_l) > 0.0) {
                        let sh = trace_bvh(hit_pos + n * 0.002, jitter_l, 1e19);
                        if (sh.t >= 1e19) {
                            let bsdf = eval_ggx_direct(n, v, jitter_l, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0));
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * 3.14159265);
                            radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                        }
                    }
                } else {
                    let to_l = lt.pos_or_dir.xyz - hit_pos;
                    let d2 = dot(to_l, to_l);
                    let d = sqrt(d2);
                    let l_dir = to_l / max(d, 1e-4);
                    if (dot(n, l_dir) > 0.0 && d < lt.params.x) {
                        let sh = trace_bvh(hit_pos + n * 0.002, l_dir, d - 0.002);
                        if (sh.t >= d - 0.002) {
                            let ratio = clamp(d / max(lt.params.x, 1e-3), 0.0, 1.0);
                            let win = max(1.0 - ratio * ratio * ratio * ratio, 0.0);
                            let att = (win * win) / (d2 + 1.0);
                            let bsdf = eval_ggx_direct(n, v, l_dir, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0));
                            let direct = throughput * bsdf * (lt.color_intensity.rgb * lt.color_intensity.w * 3.14159265 * att);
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
                    let bsdf = eval_ggx_direct(n, v, jitter_sun, mat.albedo, mat.metallic, clamp(mat.roughness, 0.04, 1.0));
                    let direct = throughput * bsdf * sun_rad;
                    radiance += select(direct, min(direct, vec3<f32>(10.0)), bounce > 0u);
                }
            }
        }

        // GGX Microfacet Importance Sampling + Energy-Conserving Indirect Scatter
        let rough = clamp(mat.roughness, 0.04, 1.0);
        let f0 = mix(vec3<f32>(0.04), mat.albedo, mat.metallic);
        let n_dot_v = max(dot(n, v), 1e-4);
        let f_view = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - n_dot_v, 5.0);
        let spec_prob = clamp(max(f_view.x, max(f_view.y, f_view.z)) * (0.5 + 0.5 * mat.metallic) + 0.15 * mat.metallic, 0.08, 0.95);

        if (pcg_next(&rng) < spec_prob) {
            let h = sample_ggx_halfvector(n, rough, pcg_next(&rng), pcg_next(&rng));
            let l = reflect(-v, h);
            let n_dot_l = dot(n, l);
            if (n_dot_l <= 0.0) {
                break;
            }
            let n_dot_h = max(dot(n, h), 1e-4);
            let v_dot_h = max(dot(v, h), 1e-4);
            let a = rough * rough;
            let r1 = rough + 1.0;
            let k = (r1 * r1) / 8.0;
            let g = (n_dot_v / (n_dot_v * (1.0 - k) + k)) * (n_dot_l / (n_dot_l * (1.0 - k) + k));
            let f_h = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - v_dot_h, 5.0);
            throughput *= (f_h * g * v_dot_h) / max(n_dot_v * n_dot_h * spec_prob, 1e-4);
            ray_dir = l;
        } else {
            let l = sample_hemisphere_cosine(n, pcg_next(&rng), pcg_next(&rng));
            let k_d = (vec3<f32>(1.0) - f_view) * (1.0 - mat.metallic);
            throughput *= (k_d * mat.albedo) / max(1.0 - spec_prob, 1e-4);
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
        let (albedo_vec, roughness, metallic, emissive, transmission, ior) = match mat {
            Material::Lambertian { albedo } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                1.0,
                0.0,
                0.0,
                0.0,
                1.5,
            ),
            Material::Metal { albedo, roughness } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                *roughness,
                1.0,
                0.0,
                0.0,
                1.5,
            ),
            Material::Dielectric { albedo, ior } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                0.05,
                0.0,
                0.0,
                1.0,
                *ior,
            ),
            Material::Emissive { radiance } => (
                *radiance,
                1.0,
                0.0,
                radiance.x.max(radiance.y).max(radiance.z),
                0.0,
                1.0,
            ),
            Material::Principled {
                base_color,
                metallic,
                roughness,
                ior,
                transmission,
                emission,
                ..
            } => (
                base_color.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                *roughness,
                *metallic,
                emission.x.max(emission.y).max(emission.z),
                *transmission,
                *ior,
            ),
            Material::Subsurface {
                albedo,
                roughness,
                ior,
                ..
            } => (
                albedo.evaluate(Vec2::ZERO, Vec3::ZERO, Vec3::Y),
                *roughness,
                0.0,
                0.0,
                0.15,
                *ior,
            ),
        };

        gpu_materials.push(GpuMaterial {
            albedo: [albedo_vec.x, albedo_vec.y, albedo_vec.z],
            roughness,
            metallic,
            emissive,
            transmission,
            ior,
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
        });
    }

    let mut gpu_nodes = Vec::new();
    flatten_bvh_node(&scene.bvh, &mut gpu_nodes, &mut gpu_triangles);
    (gpu_nodes, gpu_triangles, gpu_materials)
}

/// Packs all scene directional and point lights into GPU-aligned `GpuPtLight` records.
#[must_use]
pub fn pack_lights_for_gpu(scene: &PathTracerScene) -> Vec<GpuPtLight> {
    let mut out = Vec::with_capacity(scene.directional_lights.len() + scene.point_lights.len());
    for dl in &scene.directional_lights {
        let d = dl.to_light.normalize_or_zero();
        out.push(GpuPtLight {
            pos_or_dir: [d.x, d.y, d.z, 0.0],
            color_intensity: [dl.color.x, dl.color.y, dl.color.z, dl.intensity],
            params: [0.0; 4],
        });
    }
    for pl in &scene.point_lights {
        out.push(GpuPtLight {
            pos_or_dir: [pl.position.x, pl.position.y, pl.position.z, 1.0],
            color_intensity: [pl.color.x, pl.color.y, pl.color.z, pl.intensity],
            params: [pl.range, 0.0, 0.0, 0.0],
        });
    }
    for sp in &scene.spot_lights {
        out.push(GpuPtLight {
            pos_or_dir: [sp.position.x, sp.position.y, sp.position.z, 1.0],
            color_intensity: [sp.color.x, sp.color.y, sp.color.z, sp.intensity],
            params: [sp.range, 0.0, 0.0, 0.0],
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
                let n = (tri.n0 + tri.n1 + tri.n2).normalize_or_zero();
                out_tris.push(GpuTriangle {
                    v0: [tri.v0.x, tri.v0.y, tri.v0.z],
                    pad0: 0.0,
                    v1: [tri.v1.x, tri.v1.y, tri.v1.z],
                    pad1: 0.0,
                    v2: [tri.v2.x, tri.v2.y, tri.v2.z],
                    material_id: tri.material_id as u32,
                    normal: [n.x, n.y, n.z],
                    pad2: 0.0,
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
        assert_eq!(std::mem::size_of::<GpuTriangle>(), 64);
        let tri = GpuTriangle {
            v0: [0.0, 0.0, 0.0],
            pad0: 0.0,
            v1: [1.0, 0.0, 0.0],
            pad1: 0.0,
            v2: [0.0, 1.0, 0.0],
            material_id: 0,
            normal: [0.0, 0.0, 1.0],
            pad2: 0.0,
        };
        assert_eq!(tri.material_id, 0);
    }

    #[test]
    fn test_gpu_pathtracer_wgsl_embedded() {
        assert!(GPU_PATHTRACER_WGSL.contains("@compute"));
        assert!(GPU_PATHTRACER_WGSL.contains("intersect_triangle"));
        assert!(GPU_PATHTRACER_WGSL.contains("trace_bvh"));
        assert!(GPU_PATHTRACER_WGSL.contains("eval_ggx_direct"));
        assert!(GPU_PATHTRACER_WGSL.contains("refract("));
        assert!(GPU_PATHTRACER_WGSL.contains("accumulation_tex"));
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
