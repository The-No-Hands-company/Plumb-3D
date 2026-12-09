use crate::material::Material;
use core_math::{Vec2, Vec3};
use std::f32::consts::PI;

/// Veach two-sample power heuristic (\beta = 2) for Multiple Importance Sampling.
#[inline]
pub fn power_heuristic(pdf_a: f32, pdf_b: f32) -> f32 {
    let a = pdf_a.max(0.0);
    let b = pdf_b.max(0.0);
    let a2 = a * a;
    let denom = a2 + b * b;
    if denom <= 1e-12 {
        0.0
    } else {
        a2 / denom
    }
}

/// Returns true if the material is a pure specular/refractive delta distribution
/// (zero direct NEE probability).
#[inline]
pub fn is_delta_material(material: &Material) -> bool {
    match material {
        Material::Dielectric { .. } => true,
        Material::Metal { roughness, .. } => *roughness < 0.02,
        Material::Principled {
            roughness,
            transmission,
            ..
        } => *transmission > 0.5 && *roughness < 0.02,
        _ => false,
    }
}

#[inline]
fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    a2 / (PI * denom * denom).max(1e-6)
}

#[inline]
fn geometry_schlick_ggx(n_dot_x: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    n_dot_x / (n_dot_x * (1.0 - k) + k).max(1e-5)
}

#[inline]
fn fresnel_schlick(cos_theta: f32, f0: Vec3) -> Vec3 {
    let t = (1.0 - cos_theta.clamp(0.0, 1.0)).powi(5);
    f0 + (Vec3::ONE - f0) * t
}

/// Exact Smith GGX masking function `G1(wo)` matching Heitz VNDF importance sampling.
#[must_use]
#[inline]
pub fn geometry_smith_g1(n_dot_x: f32, alpha: f32) -> f32 {
    let cos_t = n_dot_x.clamp(1e-4, 1.0);
    let a2 = alpha * alpha;
    let tan2 = (1.0 - cos_t * cos_t) / (cos_t * cos_t);
    2.0 / (1.0 + (1.0 + a2 * tan2).sqrt())
}

/// Heitz (2018) GGX Visible Normal Distribution Function (VNDF) microfacet half-vector sampler.
/// Dramatically reduces grazing-angle specular variance compared to full-NDF sampling.
#[must_use]
pub fn sample_ggx_vndf(wo: Vec3, normal: Vec3, roughness: f32, u1: f32, u2: f32) -> Vec3 {
    let alpha = (roughness * roughness).clamp(0.002, 1.0);
    let up = if normal.y.abs() < 0.99 {
        Vec3::Y
    } else {
        Vec3::X
    };
    let tangent = up.cross(normal).normalize();
    let bitangent = normal.cross(tangent);

    // Transform view direction into tangent space (Z = normal)
    let ve = Vec3::new(wo.dot(tangent), wo.dot(bitangent), wo.dot(normal).max(1e-4));
    let vh = Vec3::new(alpha * ve.x, alpha * ve.y, ve.z).normalize_or_zero();

    let lensq = vh.x * vh.x + vh.y * vh.y;
    let t1 = if lensq > 1e-7 {
        Vec3::new(-vh.y, vh.x, 0.0) / lensq.sqrt()
    } else {
        Vec3::X
    };
    let t2 = vh.cross(t1);

    let r = u1.clamp(0.0, 0.99999).sqrt();
    let phi = 2.0 * PI * u2;
    let p1 = r * phi.cos();
    let mut p2 = r * phi.sin();
    let s = 0.5 * (1.0 + vh.z);
    p2 = (1.0 - s) * (1.0 - p1 * p1).max(0.0).sqrt() + s * p2;

    let nh = t1 * p1 + t2 * p2 + vh * (1.0 - p1 * p1 - p2 * p2).max(0.0).sqrt();
    let ne = Vec3::new(alpha * nh.x, alpha * nh.y, nh.z.max(0.0)).normalize_or_zero();

    (tangent * ne.x + bitangent * ne.y + normal * ne.z).normalize_or_zero()
}

/// Evaluates the physical BSDF value `f(wo, wi)` and its sampling `pdf(wo, wi)`
/// with respect to solid angle. `wo` points toward the viewer, `wi` toward the light.
pub fn eval_material_bsdf(
    material: &Material,
    wo: Vec3,
    wi: Vec3,
    normal: Vec3,
    uv: Vec2,
    hit_pos: Vec3,
) -> (Vec3, f32) {
    let n_dot_l = normal.dot(wi);
    let n_dot_v = normal.dot(wo);
    if n_dot_l <= 0.0 || n_dot_v <= 0.0 {
        return (Vec3::ZERO, 0.0);
    }

    match material {
        Material::Lambertian { albedo } => {
            let alb = albedo.evaluate(uv, hit_pos, normal);
            (alb / PI, n_dot_l / PI)
        }
        Material::Metal { albedo, roughness } => {
            let r = roughness.clamp(0.02, 1.0);
            let f0 = albedo.evaluate(uv, hit_pos, normal);
            eval_ggx_lobe(wo, wi, normal, n_dot_v, n_dot_l, r, f0)
        }
        Material::Principled {
            base_color,
            metallic,
            roughness,
            ior,
            transmission,
            clearcoat,
            sheen,
            ..
        } => {
            if *transmission > 0.5 && *roughness < 0.02 {
                return (Vec3::ZERO, 0.0);
            }
            let alb = base_color.evaluate(uv, hit_pos, normal);
            let m = metallic.clamp(0.0, 1.0);
            let r = roughness.clamp(0.02, 1.0);
            let f0_dielectric = ((ior - 1.0) / (ior + 1.0)).powi(2);
            let f0 = Vec3::splat(f0_dielectric).lerp(alb, m);

            let h = (wo + wi).normalize_or_zero();
            let n_dot_h = normal.dot(h).max(0.0);
            let v_dot_h = wo.dot(h).max(0.0);

            let (spec, spec_pdf) = eval_ggx_lobe_with_h(n_dot_v, n_dot_l, n_dot_h, v_dot_h, r, f0);
            let f = fresnel_schlick(v_dot_h, f0);
            let k_d = (Vec3::ONE - f) * (1.0 - m) * (1.0 - transmission.clamp(0.0, 1.0));
            let diff = k_d * alb / PI;
            let diff_pdf = n_dot_l / PI;

            // Secondary dielectric clearcoat GGX lobe (IOR 1.5 -> F0 = 0.04, roughness = 0.08)
            let coat_w = clearcoat.clamp(0.0, 1.0);
            let (coat_spec, coat_pdf) = if coat_w > 0.001 {
                let (cs, cp) =
                    eval_ggx_lobe_with_h(n_dot_v, n_dot_l, n_dot_h, v_dot_h, 0.08, Vec3::splat(0.04));
                (cs * coat_w, cp)
            } else {
                (Vec3::ZERO, 0.0)
            };

            // Retroreflective grazing sheen lobe for cloth/velvet
            let sheen_w = sheen.clamp(0.0, 1.0);
            let sheen_lobe = if sheen_w > 0.001 {
                let grazing = (1.0 - v_dot_h.clamp(0.0, 1.0)).powi(5);
                let tint = alb.lerp(Vec3::ONE, 0.5);
                tint * (sheen_w * grazing * 0.5 / PI)
            } else {
                Vec3::ZERO
            };

            let spec_weight = 0.5 + 0.5 * m;
            let base_pdf = spec_weight * spec_pdf + (1.0 - spec_weight) * diff_pdf;
            let pdf = if coat_w > 0.001 {
                0.25 * coat_w * coat_pdf + (1.0 - 0.25 * coat_w) * base_pdf
            } else {
                base_pdf
            };
            (diff + spec + coat_spec + sheen_lobe, pdf)
        }
        Material::Subsurface { albedo, .. } => {
            let alb = albedo.evaluate(uv, hit_pos, normal);
            (alb / PI, n_dot_l / PI)
        }
        Material::Dielectric { .. } | Material::Emissive { .. } => (Vec3::ZERO, 0.0),
    }
}

fn eval_ggx_lobe(
    wo: Vec3,
    wi: Vec3,
    normal: Vec3,
    n_dot_v: f32,
    n_dot_l: f32,
    roughness: f32,
    f0: Vec3,
) -> (Vec3, f32) {
    let h = (wo + wi).normalize_or_zero();
    let n_dot_h = normal.dot(h).max(0.0);
    let v_dot_h = wo.dot(h).max(0.0);
    eval_ggx_lobe_with_h(n_dot_v, n_dot_l, n_dot_h, v_dot_h, roughness, f0)
}

fn eval_ggx_lobe_with_h(
    n_dot_v: f32,
    n_dot_l: f32,
    n_dot_h: f32,
    v_dot_h: f32,
    roughness: f32,
    f0: Vec3,
) -> (Vec3, f32) {
    let ndf = distribution_ggx(n_dot_h, roughness);
    let g = geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
    let f = fresnel_schlick(v_dot_h, f0);
    let spec = (f * (ndf * g)) / (4.0 * n_dot_v * n_dot_l).max(1e-5);
    let pdf = (ndf * n_dot_h) / (4.0 * v_dot_h).max(1e-5);
    (spec, pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_heuristic_weights_sum_to_one() {
        let w_a = power_heuristic(2.0, 0.5);
        let w_b = power_heuristic(0.5, 2.0);
        assert!((w_a + w_b - 1.0).abs() < 1e-5);
        assert!(w_a > w_b);
        assert_eq!(power_heuristic(0.0, 0.0), 0.0);
    }

    #[test]
    fn test_bsdf_eval_produces_specular_and_diffuse_for_principled() {
        let mat = Material::principled(Vec3::new(0.8, 0.2, 0.2), 0.5, 0.25, 1.5, 0.0, Vec3::ZERO);
        let n = Vec3::Y;
        let wo = Vec3::new(0.0, 0.707, 0.707).normalize();
        let wi = Vec3::new(0.0, 0.707, -0.707).normalize();
        let (f, pdf) = eval_material_bsdf(&mat, wo, wi, n, Vec2::ZERO, Vec3::ZERO);
        assert!(f.x > 0.0 && f.y > 0.0 && f.z > 0.0);
        assert!(pdf > 0.0);
    }

    #[test]
    fn test_sample_ggx_vndf_produces_upper_hemisphere_half_vectors() {
        let n = Vec3::Y;
        let wo = Vec3::new(0.6, 0.2, 0.0).normalize();
        for i in 0..32 {
            let u1 = ((i as f32 + 0.5) * 0.618_034).fract();
            let u2 = ((i as f32 + 0.25) * 0.381_966).fract();
            let h = sample_ggx_vndf(wo, n, 0.35, u1, u2);
            assert!(h.length_squared() > 0.99);
            assert!(h.dot(n) >= 0.0, "VNDF half-vector must be in upper hemisphere");
            assert!(h.dot(wo) >= -1e-4, "VNDF half-vector must be visible from wo");
        }
    }

    #[test]
    fn test_bsdf_eval_clearcoat_and_sheen_boost_response() {
        let base = Material::principled(Vec3::new(0.4, 0.1, 0.1), 0.0, 0.6, 1.5, 0.0, Vec3::ZERO);
        let coated = Material::principled_full(
            Vec3::new(0.4, 0.1, 0.1),
            None,
            0.0,
            0.6,
            1.5,
            0.0,
            Vec3::ZERO,
            1.0,
            0.8,
        );
        let n = Vec3::Y;
        let wo = Vec3::new(0.0, 0.3, 0.95).normalize();
        let wi = Vec3::new(0.0, 0.3, -0.95).normalize();
        let (f_base, _) = eval_material_bsdf(&base, wo, wi, n, Vec2::ZERO, Vec3::ZERO);
        let (f_coat, _) = eval_material_bsdf(&coated, wo, wi, n, Vec2::ZERO, Vec3::ZERO);
        assert!(f_coat.x > f_base.x && f_coat.y > f_base.y && f_coat.z > f_base.z);
    }
}
