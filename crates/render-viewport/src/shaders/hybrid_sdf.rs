//! Depth-composited SDF & Mandelbulb raymarch WGSL shader (Phase D).
//! Outputs `@builtin(frag_depth)` so implicit SDFs/fractals intersect rasterized meshes cleanly.

pub const HYBRID_SDF_RAYMARCH_SHADER: &str = r#"
struct SdfUniform {
    inv_view_proj: mat4x4<f32>,
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    center_radius: vec4<f32>,
    color_kind: vec4<f32>,
    fractal_params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u_sdf: SdfUniform;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    var out: VsOut;
    let p = pos[vid];
    out.clip_pos = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

fn sdf_mandelbulb(p: vec3<f32>, power: f32, iterations: i32, bailout: f32) -> f32 {
    var z = p;
    var dr = 1.0;
    var r = 0.0;
    for (var i = 0; i < 16; i = i + 1) {
        if (i >= iterations) { break; }
        r = length(z);
        if (r > bailout) { break; }
        let theta = acos(clamp(z.z / max(r, 1e-5), -1.0, 1.0));
        let phi = atan2(z.y, z.x);
        dr = pow(r, power - 1.0) * power * dr + 1.0;
        let zr = pow(r, power);
        let nt = theta * power;
        let np = phi * power;
        z = zr * vec3<f32>(sin(nt) * cos(np), sin(np) * sin(nt), cos(nt)) + p;
    }
    return 0.5 * log(max(r, 1e-5)) * r / max(dr, 1e-5);
}

fn eval_sdf(world_p: vec3<f32>) -> f32 {
    let p = world_p - u_sdf.center_radius.xyz;
    let r = max(u_sdf.center_radius.w, 0.05);
    let kind = u32(u_sdf.color_kind.w + 0.5);
    if (kind == 1u) {
        let q = abs(p) - vec3<f32>(r * 0.75);
        return length(max(q, vec3<f32>(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - r * 0.1;
    } else if (kind == 2u) {
        let q = vec2<f32>(length(p.xz) - r * 0.7, p.y);
        return length(q) - r * 0.25;
    } else if (kind == 3u) {
        let power = clamp(u_sdf.fractal_params.x, 2.0, 16.0);
        let iters = clamp(i32(u_sdf.fractal_params.y + 0.5), 1, 16);
        let bailout = clamp(u_sdf.fractal_params.z, 1.2, 8.0);
        return sdf_mandelbulb(p / r, power, iters, bailout) * r;
    }
    return length(p) - r;
}

fn estimate_normal(p: vec3<f32>) -> vec3<f32> {
    let e = 0.0015;
    return normalize(vec3<f32>(
        eval_sdf(p + vec3<f32>(e, 0.0, 0.0)) - eval_sdf(p - vec3<f32>(e, 0.0, 0.0)),
        eval_sdf(p + vec3<f32>(0.0, e, 0.0)) - eval_sdf(p - vec3<f32>(0.0, e, 0.0)),
        eval_sdf(p + vec3<f32>(0.0, 0.0, e)) - eval_sdf(p - vec3<f32>(0.0, 0.0, e))
    ));
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_main(in: VsOut) -> FragOut {
    let near_h = u_sdf.inv_view_proj * vec4<f32>(in.ndc, 0.0, 1.0);
    let far_h = u_sdf.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let ro = near_h.xyz / near_h.w;
    let rd = normalize((far_h.xyz / far_h.w) - ro);

    var t = 0.0;
    var hit = false;
    for (var step = 0; step < 96; step = step + 1) {
        let p = ro + rd * t;
        let d = eval_sdf(p);
        if (d < 0.001) {
            hit = true;
            break;
        }
        t = t + d;
        if (t > 200.0) { break; }
    }
    if (!hit) { discard; }

    let hit_pos = ro + rd * t;
    let n = estimate_normal(hit_pos);
    let light_dir = normalize(vec3<f32>(0.45, 0.8, 0.35));
    let diff = max(dot(n, light_dir), 0.12);
    let clip = u_sdf.view_proj * vec4<f32>(hit_pos, 1.0);

    var out: FragOut;
    out.color = vec4<f32>(u_sdf.color_kind.rgb * diff, 1.0);
    out.depth = clamp(clip.z / clip.w, 0.0, 1.0);
    return out;
}
"#;
