use core_math::Vec3;
use std::f32::consts::{PI, TAU};

/// 2D Marginal + Conditional CDF importance sampler for equirectangular environment maps
/// and procedural sky domes (Cycles / PBRT-style MIS environment sampling).
#[derive(Debug, Clone)]
pub struct EnvImportanceTable {
    pub width: usize,
    pub height: usize,
    marginal_cdf: Vec<f32>,
    conditional_cdfs: Vec<Vec<f32>>,
    cell_probs: Vec<f32>,
}

impl EnvImportanceTable {
    /// Builds an importance sampling table by evaluating `eval(dir)` over a `width x height`
    /// equirectangular spherical grid.
    pub fn build_from_fn<F: Fn(Vec3) -> Vec3>(width: usize, height: usize, eval: F) -> Self {
        let w = width.max(4);
        let h = height.max(4);
        let mut weights = vec![0.0_f32; w * h];
        let mut row_sums = vec![0.0_f32; h];
        let mut total_sum = 0.0_f32;

        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            let theta = v * PI; // 0 (zenith +Y) .. PI (nadir -Y)
            let sin_theta = theta.sin().max(1e-4);
            let mut r_sum = 0.0_f32;

            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let dir = uv_to_dir(u, v);
                let rad = eval(dir);
                let lum = (0.2126 * rad.x + 0.7152 * rad.y + 0.0722 * rad.z).max(1e-4);
                let weight = lum * sin_theta;
                weights[y * w + x] = weight;
                r_sum += weight;
            }
            row_sums[y] = r_sum;
            total_sum += r_sum;
        }

        let inv_total = if total_sum > 1e-8 {
            1.0 / total_sum
        } else {
            1.0 / (w * h) as f32
        };

        let mut marginal_cdf = Vec::with_capacity(h + 1);
        marginal_cdf.push(0.0);
        let mut accum_m = 0.0_f32;
        for &rs in &row_sums {
            accum_m += rs * inv_total;
            marginal_cdf.push(accum_m);
        }
        if let Some(last) = marginal_cdf.last_mut() {
            *last = 1.0;
        }

        let mut conditional_cdfs = Vec::with_capacity(h);
        let mut cell_probs = vec![0.0_f32; w * h];
        for (y, &rs) in row_sums.iter().enumerate() {
            let mut row_cdf = Vec::with_capacity(w + 1);
            row_cdf.push(0.0);
            let inv_row = if rs > 1e-8 { 1.0 / rs } else { 1.0 / w as f32 };
            let mut accum_c = 0.0_f32;
            for x in 0..w {
                let wt = weights[y * w + x];
                accum_c += wt * inv_row;
                row_cdf.push(accum_c);
                cell_probs[y * w + x] = wt * inv_total;
            }
            if let Some(last) = row_cdf.last_mut() {
                *last = 1.0;
            }
            conditional_cdfs.push(row_cdf);
        }

        Self {
            width: w,
            height: h,
            marginal_cdf,
            conditional_cdfs,
            cell_probs,
        }
    }

    /// Importance-samples a world-space unit direction `(dir, pdf_solid_angle)` from `(u1, u2) in [0, 1)^2`.
    pub fn sample(&self, u1: f32, u2: f32) -> (Vec3, f32) {
        let u1 = u1.clamp(0.0, 0.999999);
        let u2 = u2.clamp(0.0, 0.999999);

        let (y, v_frac) = sample_cdf(&self.marginal_cdf, u1);
        let (x, u_frac) = sample_cdf(&self.conditional_cdfs[y], u2);

        let u = (x as f32 + u_frac) / self.width as f32;
        let v = (y as f32 + v_frac) / self.height as f32;
        let dir = uv_to_dir(u, v);

        let theta = (v * PI).clamp(1e-4, PI - 1e-4);
        let sin_theta = theta.sin().max(1e-4);
        let p_uv = self.cell_probs[y * self.width + x] * (self.width * self.height) as f32;
        let pdf_sa = p_uv / (2.0 * PI * PI * sin_theta);
        (dir, pdf_sa.max(1e-6))
    }

    /// Evaluates the solid-angle PDF of sampling `dir` from this environment table.
    pub fn pdf(&self, dir: Vec3) -> f32 {
        let (u, v) = dir_to_uv(dir);
        let x = ((u * self.width as f32) as usize).min(self.width - 1);
        let y = ((v * self.height as f32) as usize).min(self.height - 1);
        let theta = (v * PI).clamp(1e-4, PI - 1e-4);
        let sin_theta = theta.sin().max(1e-4);
        let p_uv = self.cell_probs[y * self.width + x] * (self.width * self.height) as f32;
        (p_uv / (2.0 * PI * PI * sin_theta)).max(1e-6)
    }
}

#[inline]
fn sample_cdf(cdf: &[f32], u: f32) -> (usize, f32) {
    let n = cdf.len().saturating_sub(1).max(1);
    let idx = cdf
        .partition_point(|&c| c <= u)
        .saturating_sub(1)
        .min(n - 1);
    let c0 = cdf[idx];
    let c1 = cdf[idx + 1];
    let span = (c1 - c0).max(1e-6);
    let frac = ((u - c0) / span).clamp(0.0, 1.0);
    (idx, frac)
}

#[inline]
pub fn dir_to_uv(dir: Vec3) -> (f32, f32) {
    let d = dir.normalize_or_zero();
    let theta = d.z.atan2(d.x);
    let phi = d.y.clamp(-1.0, 1.0).asin();
    let u = (theta / TAU + 0.5).rem_euclid(1.0);
    let v = (0.5 - phi / PI).clamp(0.0, 1.0);
    (u, v)
}

#[inline]
pub fn uv_to_dir(u: f32, v: f32) -> Vec3 {
    let theta = (u - 0.5) * TAU;
    let phi = (0.5 - v) * PI;
    let cos_phi = phi.cos();
    Vec3::new(cos_phi * theta.cos(), phi.sin(), cos_phi * theta.sin()).normalize_or_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_importance_table_concentrates_samples_on_bright_sun_region() {
        let sun_dir = Vec3::new(0.6, 0.7, 0.3).normalize();
        let table = EnvImportanceTable::build_from_fn(64, 32, |d| {
            if d.dot(sun_dir) > 0.92 {
                Vec3::splat(80.0)
            } else {
                Vec3::splat(0.1)
            }
        });

        let mut hits = 0;
        let n = 200;
        for i in 0..n {
            let u1 = ((i as f32 + 0.37) * 0.618_034).fract();
            let u2 = ((i as f32 + 0.71) * 0.381_966).fract();
            let (dir, pdf) = table.sample(u1, u2);
            assert!(pdf > 0.0 && dir.length_squared() > 0.99);
            if dir.dot(sun_dir) > 0.85 {
                hits += 1;
            }
        }
        assert!(hits > n / 2, "Expected majority of samples near bright sun, got {hits}/{n}");
        assert!(table.pdf(sun_dir) > table.pdf(-sun_dir));
    }
}
