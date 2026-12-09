use crate::bsdf::{eval_material_bsdf, is_delta_material, power_heuristic};
use crate::material::Material;
use crate::scene::PathTracerScene;
use core_math::{Ray, Vec3};

const INDIRECT_FIREFLY_CLAMP: f32 = 10.0;

/// Result of a single Monte Carlo path sample, including first-hit AOVs for feature-guided denoising.
#[derive(Debug, Clone, Copy, Default)]
pub struct PathTraceSample {
    pub radiance: Vec3,
    pub albedo: Vec3,
    pub normal: Vec3,
    pub depth: f32,
    pub material_id: u32,
}

/// Henyey-Greenstein phase function for anisotropic atmospheric scattering (`g in [-0.99, 0.99]`).
#[must_use]
#[inline]
pub fn henyey_greenstein_phase(cos_theta: f32, g: f32) -> f32 {
    let g = g.clamp(-0.99, 0.99);
    let g2 = g * g;
    let denom = (1.0 + g2 - 2.0 * g * cos_theta).max(1e-4);
    (1.0 - g2) / (4.0 * std::f32::consts::PI * denom * denom.sqrt())
}

#[inline]
fn clamp_indirect(contrib: Vec3, bounce: u32) -> Vec3 {
    if bounce == 0 {
        return contrib;
    }
    let max_c = contrib.x.max(contrib.y).max(contrib.z);
    if max_c > INDIRECT_FIREFLY_CLAMP {
        contrib * (INDIRECT_FIREFLY_CLAMP / max_c)
    } else {
        contrib
    }
}

/// Evaluates radiance along a ray through Monte Carlo path tracing.
pub fn trace_path(
    scene: &PathTracerScene,
    initial_ray: &Ray,
    max_bounces: u32,
    rng: &mut impl FnMut() -> f32,
) -> Vec3 {
    trace_path_with_aovs(scene, initial_ray, max_bounces, rng).radiance
}

/// Evaluates radiance and first-hit feature AOVs (albedo, normal) along a ray using
/// Veach Power-Heuristic Multiple Importance Sampling (MIS) and Next Event Estimation (NEE).
pub fn trace_path_with_aovs(
    scene: &PathTracerScene,
    initial_ray: &Ray,
    max_bounces: u32,
    rng: &mut impl FnMut() -> f32,
) -> PathTraceSample {
    let mut ray = *initial_ray;
    let mut throughput = Vec3::ONE;
    let mut accumulated_radiance = Vec3::ZERO;
    let mut aov_albedo = Vec3::ZERO;
    let mut aov_normal = Vec3::ZERO;
    let mut aov_depth = 0.0_f32;
    let mut aov_mat_id = 0_u32;
    let mut recorded_aov = false;
    let mut prev_bsdf_pdf = 0.0_f32;
    let mut prev_was_delta = true;

    for bounce in 0..max_bounces {
        let hit_opt = scene.intersect(&ray, 1e-4, 1e5);
        if let Some(fog) = scene.volumetric_fog.filter(|f| f.density > 1e-5) {
            let seg_dist = hit_opt
                .as_ref()
                .map_or(fog.max_distance, |h| h.t.min(fog.max_distance));
            let transmittance = (-fog.density * seg_dist).exp();
            let scatter_t = seg_dist * rng();
            let scatter_pos = ray.origin + ray.direction * scatter_t;
            let scatter_weight = (1.0 - transmittance) * fog.scatter_color;
            for dl in &scene.directional_lights {
                let s_ray = Ray::new(scatter_pos, dl.to_light);
                if scene.intersect(&s_ray, 1e-3, 1e5).is_none() {
                    let phase = henyey_greenstein_phase(ray.direction.dot(dl.to_light), fog.anisotropy);
                    accumulated_radiance +=
                        clamp_indirect(throughput * scatter_weight * dl.color * (dl.intensity * phase), bounce);
                }
            }
            throughput *= transmittance;
        }

        let Some(mut hit) = hit_opt else {
            let sky = scene.sky_radiance(ray.direction);
            let mis_w = if bounce == 0 || prev_was_delta {
                1.0
            } else if let Some(ref env_table) = scene.env_table {
                let env_pdf = env_table.pdf(ray.direction);
                power_heuristic(prev_bsdf_pdf, env_pdf)
            } else {
                1.0
            };
            accumulated_radiance += clamp_indirect(throughput * sky * mis_w, bounce);
            if !recorded_aov {
                aov_albedo = sky.clamp(Vec3::ZERO, Vec3::ONE);
                aov_normal = -ray.direction.normalize_or_zero();
            }
            break;
        };

        if scene.bevel_radius > 0.0 {
            hit.normal = crate::bevel_normal::compute_beveled_normal(
                scene,
                hit.position,
                hit.normal,
                scene.bevel_radius,
            );
        }

        let material = &scene.materials[hit.material_id % scene.materials.len()];
        let eff_normal = material.perturbed_normal(hit.uv, hit.position, hit.normal);
        let wo = (-ray.direction).normalize_or_zero();

        if !recorded_aov && (!is_delta_material(material) || bounce + 1 == max_bounces) {
            aov_albedo = material.albedo(hit.uv, hit.position, eff_normal);
            aov_normal = eff_normal;
            aov_depth = hit.t;
            aov_mat_id = (hit.material_id as u32).saturating_add(1);
            recorded_aov = true;
        }

        // 1. Direct surface emission (MIS-weighted on non-delta indirect bounces)
        let emission = material.emission();
        if emission.length_squared() > 0.0 {
            let mis_w = if bounce == 0 || prev_was_delta || scene.emissive_triangles.is_empty() {
                1.0
            } else {
                let area = scene
                    .emissive_triangles
                    .iter()
                    .find(|t| t.material_id == hit.material_id)
                    .map(|t| 0.5 * (t.v1 - t.v0).cross(t.v2 - t.v0).length())
                    .unwrap_or(1.0)
                    .max(1e-6);
                let cos_light = (-ray.direction.normalize_or_zero())
                    .dot(hit.normal)
                    .abs()
                    .max(1e-4);
                let dist_sq = hit.t * hit.t;
                let light_pdf_sa =
                    dist_sq / (area * cos_light * scene.emissive_triangles.len() as f32);
                power_heuristic(prev_bsdf_pdf, light_pdf_sa)
            };
            accumulated_radiance += clamp_indirect(throughput * emission * mis_w, bounce);
            break;
        }

        // 2. Next Event Estimation (NEE) with full BSDF evaluation & MIS
        // 2a. Emissive Meshes (Area Lights)
        if !scene.emissive_triangles.is_empty() && !is_delta_material(material) {
            let light_idx = ((rng() * scene.emissive_triangles.len() as f32) as usize)
                .min(scene.emissive_triangles.len() - 1);
            let light_tri = &scene.emissive_triangles[light_idx];

            let r1 = rng().sqrt();
            let r2 = rng();
            let u = 1.0 - r1;
            let v = r2 * r1;
            let w = 1.0 - u - v;
            let light_pos = light_tri.v0 * u + light_tri.v1 * v + light_tri.v2 * w;

            let to_light = light_pos - hit.position;
            let dist_sq = to_light.length_squared();
            let dist = dist_sq.sqrt();
            let light_dir = to_light / dist.max(1e-4);

            let cos_theta = eff_normal.dot(light_dir);
            let light_normal =
                (light_tri.n0 * u + light_tri.n1 * v + light_tri.n2 * w).normalize_or_zero();
            let cos_light = (-light_dir).dot(light_normal);

            if cos_theta > 0.0 && cos_light > 0.0 {
                let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, light_dir);
                if let Some(shadow_hit) = scene.intersect(&shadow_ray, 1e-4, dist - 1e-3) {
                    if shadow_hit.material_id == light_tri.material_id {
                        let light_mat =
                            &scene.materials[light_tri.material_id % scene.materials.len()];
                        let light_emission = light_mat.emission();

                        let edge1 = light_tri.v1 - light_tri.v0;
                        let edge2 = light_tri.v2 - light_tri.v0;
                        let area = 0.5 * edge1.cross(edge2).length();
                        let light_pdf_sa = dist_sq
                            / (area.max(1e-6)
                                * cos_light
                                * scene.emissive_triangles.len() as f32);

                        let (f_bsdf, bsdf_pdf) = eval_material_bsdf(
                            material,
                            wo,
                            light_dir,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        if bsdf_pdf > 0.0 && light_pdf_sa > 1e-6 {
                            let mis_w = power_heuristic(light_pdf_sa, bsdf_pdf);
                            let contrib = throughput
                                * f_bsdf
                                * light_emission
                                * (cos_theta * mis_w / light_pdf_sa);
                            accumulated_radiance += clamp_indirect(contrib, bounce);
                        }
                    }
                }
            }
        }

        // 2b. Directional Lights (Solar / Celestial Illumination)
        if !is_delta_material(material) {
            for dir_light in &scene.directional_lights {
                let cos_theta = eff_normal.dot(dir_light.to_light);
                if cos_theta > 0.0 {
                    let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, dir_light.to_light);
                    if scene.intersect(&shadow_ray, 0.02, 1e5).is_none() {
                        let (f_bsdf, _) = eval_material_bsdf(
                            material,
                            wo,
                            dir_light.to_light,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        // Scale by PI to preserve calibrated directional illuminance convention
                        let contrib = throughput
                            * f_bsdf
                            * dir_light.color
                            * (dir_light.intensity * std::f32::consts::PI * cos_theta);
                        accumulated_radiance += clamp_indirect(contrib, bounce);
                    }
                }
            }

            // 2c-spot. Spot Lights (Directional Cone Sources)
            for sp_light in &scene.spot_lights {
                let to_light = sp_light.position - hit.position;
                let dist_sq = to_light.length_squared();
                let dist = dist_sq.sqrt();
                let light_dir = to_light / dist.max(1e-4);
                let cos_theta = eff_normal.dot(light_dir);
                let cos_cone = (-light_dir).dot(sp_light.direction);
                if cos_theta > 0.0 && dist < sp_light.range && cos_cone > sp_light.cos_outer {
                    let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, light_dir);
                    if scene.intersect(&shadow_ray, 1e-4, dist - 1e-3).is_none() {
                        let cone_t = ((cos_cone - sp_light.cos_outer)
                            / (sp_light.cos_inner - sp_light.cos_outer).max(1e-4))
                        .clamp(0.0, 1.0);
                        let cone_falloff = cone_t * cone_t * (3.0 - 2.0 * cone_t);
                        let ratio = (dist / sp_light.range.max(1e-3)).clamp(0.0, 1.0);
                        let win = (1.0 - ratio.powi(4)).max(0.0);
                        let att = (win * win * cone_falloff) / (dist_sq + 1.0);
                        let (f_bsdf, _) = eval_material_bsdf(
                            material,
                            wo,
                            light_dir,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        let contrib = throughput
                            * f_bsdf
                            * sp_light.color
                            * (sp_light.intensity * std::f32::consts::PI * att * cos_theta);
                        accumulated_radiance += clamp_indirect(contrib, bounce);
                    }
                }
            }

            // 2d. Physical Rectangular Area Lights (Softboxes)
            for area_light in &scene.area_lights {
                let u = rng();
                let v = rng();
                let light_pos =
                    area_light.corner + area_light.edge_u * u + area_light.edge_v * v;
                let to_light = light_pos - hit.position;
                let dist_sq = to_light.length_squared();
                let dist = dist_sq.sqrt();
                let light_dir = to_light / dist.max(1e-4);
                let cos_theta = eff_normal.dot(light_dir);
                let cos_light = (-light_dir).dot(area_light.normal);
                if cos_theta > 0.0 && cos_light > 0.0 {
                    let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, light_dir);
                    if scene.intersect(&shadow_ray, 1e-4, dist - 1e-3).is_none() {
                        let (f_bsdf, _) = eval_material_bsdf(
                            material,
                            wo,
                            light_dir,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        let contrib = throughput
                            * f_bsdf
                            * area_light.color
                            * (area_light.intensity
                                * area_light.area
                                * cos_theta
                                * cos_light
                                / dist_sq.max(1e-4));
                        accumulated_radiance += clamp_indirect(contrib, bounce);
                    }
                }
            }

            // 2c. Point Lights (Omni Sources)
            for pt_light in &scene.point_lights {
                let to_light = pt_light.position - hit.position;
                let dist_sq = to_light.length_squared();
                let dist = dist_sq.sqrt();
                let light_dir = to_light / dist.max(1e-4);
                let cos_theta = eff_normal.dot(light_dir);
                if cos_theta > 0.0 {
                    let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, light_dir);
                    if scene.intersect(&shadow_ray, 1e-4, dist - 1e-3).is_none() {
                        let d_over_r = (dist / pt_light.range.max(0.1)).clamp(0.0, 1.0);
                        let win =
                            (1.0 - d_over_r * d_over_r * d_over_r * d_over_r).clamp(0.0, 1.0);
                        let att = (win * win) / (dist_sq + 1.0);
                        let (f_bsdf, _) = eval_material_bsdf(
                            material,
                            wo,
                            light_dir,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        let contrib = throughput
                            * f_bsdf
                            * pt_light.color
                            * (pt_light.intensity * std::f32::consts::PI * att * cos_theta);
                        accumulated_radiance += clamp_indirect(contrib, bounce);
                    }
                }
            }

            // 2d. Environment / HDRI Importance Sampling (MIS)
            if let Some(ref env_table) = scene.env_table {
                let (env_dir, env_pdf) = env_table.sample(rng(), rng());
                let cos_theta = eff_normal.dot(env_dir);
                if cos_theta > 0.0 && env_pdf > 1e-6 {
                    let shadow_ray = Ray::new(hit.position + hit.normal * 1e-4, env_dir);
                    if scene.intersect(&shadow_ray, 1e-4, 1e5).is_none() {
                        let (f_bsdf, bsdf_pdf) = eval_material_bsdf(
                            material,
                            wo,
                            env_dir,
                            eff_normal,
                            hit.uv,
                            hit.position,
                        );
                        if bsdf_pdf > 0.0 {
                            let mis_w = power_heuristic(env_pdf, bsdf_pdf);
                            let env_rad = scene.sky_radiance(env_dir);
                            let contrib = throughput
                                * f_bsdf
                                * env_rad
                                * (cos_theta * mis_w / env_pdf);
                            accumulated_radiance += clamp_indirect(contrib, bounce);
                        }
                    }
                }
            }
        }

        // 3. Scatter indirect ray using BSDF
        let Some(sample) = material.sample(&ray, hit.position, hit.normal, hit.uv, rng) else {
            break;
        };

        prev_was_delta = is_delta_material(material)
            || matches!(material, Material::Dielectric { .. });
        let (_, bsdf_pdf) = eval_material_bsdf(
            material,
            wo,
            sample.scattered_ray.direction.normalize_or_zero(),
            eff_normal,
            hit.uv,
            hit.position,
        );
        prev_bsdf_pdf = bsdf_pdf;
        throughput *= sample.attenuation;
        ray = sample.scattered_ray;

        // 4. Russian Roulette termination after 3 bounces
        if bounce >= 3 {
            let p = throughput
                .x
                .max(throughput.y)
                .max(throughput.z)
                .clamp(0.05, 0.95);
            if rng() > p {
                break;
            }
            throughput /= p;
        }
    }

    PathTraceSample {
        radiance: accumulated_radiance,
        albedo: aov_albedo,
        normal: aov_normal,
        depth: aov_depth,
        material_id: aov_mat_id,
    }
}
