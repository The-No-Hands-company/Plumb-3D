/// Spherical Harmonics (L0+L1+L2 = 9 coefficients) irradiance probe.
///
/// Each coefficient is RGB. Encodes low-frequency diffuse irradiance from an
/// environment map or procedural sky without requiring a texture lookup.
#[derive(Debug, Clone)]
pub struct IblSh9 {
    pub coeffs: [[f32; 3]; 9],
}

impl Default for IblSh9 {
    fn default() -> Self {
        Self { coeffs: [[0.0; 3]; 9] }
    }
}

/// User-facing IBL probe settings exposed in the Render Dialog.
#[derive(Debug, Clone)]
pub struct IblProbeSettings {
    pub enabled: bool,
    /// Overall IBL multiplier [0, 4].
    pub intensity: f32,
    /// Sky zenith colour tint (linear sRGB).
    pub sky_tint: [f32; 3],
    /// Horizon colour tint.
    pub horizon_tint: [f32; 3],
    /// Ground colour tint.
    pub ground_tint: [f32; 3],
    /// Rotates the environment around the Y axis (degrees).
    pub rotation_deg: f32,
}

impl Default for IblProbeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            intensity: 1.0,
            sky_tint: [0.46, 0.54, 0.66],
            horizon_tint: [0.26, 0.29, 0.35],
            ground_tint: [0.10, 0.11, 0.13],
            rotation_deg: 0.0,
        }
    }
}

/// Evaluates the analytical procedural sky used by the mesh shader for a
/// given direction. Used to numerically integrate SH coefficients.
fn sample_sky(dir: [f32; 3], settings: &IblProbeSettings) -> [f32; 3] {
    let y = dir[1].clamp(-1.0, 1.0);
    let sky = lerp3(settings.horizon_tint, settings.sky_tint, y.max(0.0).powf(0.65));
    let env = if y >= 0.0 {
        sky
    } else {
        lerp3(settings.horizon_tint, settings.ground_tint, (-y).max(0.0).powf(0.55))
    };
    // Softbox highlights — match mesh.rs dual-box setup
    let box1_dir = normalize3([0.55, 0.72, 0.42]);
    let box2_dir = normalize3([-0.68, 0.45, -0.58]);
    let box1 = dot3(dir, box1_dir).max(0.0).powf(14.0);
    let box2 = dot3(dir, box2_dir).max(0.0).powf(10.0);
    [
        (env[0] + box1 * 1.0 + box2 * 0.60) * settings.intensity,
        (env[1] + box1 * 0.96 + box2 * 0.76) * settings.intensity,
        (env[2] + box1 * 0.90 + box2 * 1.0) * settings.intensity,
    ]
}

/// Computes L0+L1+L2 Spherical Harmonics irradiance coefficients from the
/// procedural sky described by `settings`.
///
/// Uses a Fibonacci-lattice hemisphere integration (N=512 samples per hemisphere,
/// 1024 total) for a good balance of accuracy and compile-time cost.
#[must_use]
pub fn compute_sh_from_procedural(settings: &IblProbeSettings) -> IblSh9 {
    const N: usize = 1024;
    let mut coeffs = [[0.0_f32; 3]; 9];
    let golden_angle: f32 = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
    let rot_rad = settings.rotation_deg.to_radians();
    let (sin_r, cos_r) = rot_rad.sin_cos();

    for k in 0..N {
        let t = k as f32 / N as f32;
        let cos_theta = 1.0 - 2.0 * t;
        let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
        let phi = golden_angle * k as f32;
        let (sin_phi, cos_phi) = phi.sin_cos();

        let x_raw = sin_theta * cos_phi;
        let z_raw = sin_theta * sin_phi;
        // Apply Y-axis rotation for environment rotation
        let x = x_raw * cos_r - z_raw * sin_r;
        let z = x_raw * sin_r + z_raw * cos_r;
        let dir = [x, cos_theta, z];

        let col = sample_sky(dir, settings);
        // SH basis functions (real, orthonormal)
        let sh = sh9_basis(dir);
        for b in 0..9 {
            for c in 0..3 {
                coeffs[b][c] += col[c] * sh[b];
            }
        }
    }

    // Monte-Carlo weight: 4π / N
    let weight = 4.0 * std::f32::consts::PI / N as f32;
    for b in 0..9 {
        for c in 0..3 {
            coeffs[b][c] *= weight;
        }
    }
    IblSh9 { coeffs }
}

/// Evaluates SH9 irradiance at a surface normal, returning linear-RGB irradiance.
#[must_use]
pub fn eval_sh_irradiance(sh: &IblSh9, normal: [f32; 3]) -> [f32; 3] {
    let basis = sh9_basis(normal);
    let mut out = [0.0_f32; 3];
    // Lambertian convolution coefficients (Basri & Jacobs 2003)
    const ZH: [f32; 3] = [
        std::f32::consts::PI,
        2.0 * std::f32::consts::PI / 3.0,
        std::f32::consts::PI / 4.0,
    ];
    let band_scale = [ZH[0], ZH[1], ZH[1], ZH[1], ZH[2], ZH[2], ZH[2], ZH[2], ZH[2]];
    for b in 0..9 {
        for c in 0..3 {
            out[c] += sh.coeffs[b][c] * basis[b] * band_scale[b];
        }
    }
    out
}

// ── SH9 basis ────────────────────────────────────────────────────────────────

fn sh9_basis(dir: [f32; 3]) -> [f32; 9] {
    let [x, y, z] = dir;
    let pi = std::f32::consts::PI;
    [
        (1.0 / (2.0 * pi.sqrt())),                                // L0
        (3.0_f32.sqrt() / (2.0 * pi.sqrt())) * y,                 // L1,0
        (3.0_f32.sqrt() / (2.0 * pi.sqrt())) * z,                 // L1,1
        (3.0_f32.sqrt() / (2.0 * pi.sqrt())) * x,                 // L1,2
        (15.0_f32.sqrt() / (2.0 * pi.sqrt())) * x * y,            // L2,-2
        (15.0_f32.sqrt() / (2.0 * pi.sqrt())) * y * z,            // L2,-1
        (5.0_f32.sqrt() / (4.0 * pi.sqrt())) * (3.0 * z * z - 1.0), // L2,0
        (15.0_f32.sqrt() / (2.0 * pi.sqrt())) * x * z,            // L2,1
        (15.0_f32.sqrt() / (4.0 * pi.sqrt())) * (x * x - y * y), // L2,2
    ]
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = dot3(v, v).sqrt().max(1e-8);
    [v[0] / len, v[1] / len, v[2] / len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_sh_energy_is_positive() {
        let settings = IblProbeSettings::default();
        let sh = compute_sh_from_procedural(&settings);
        // L0 (DC term) must be positive for any sky with positive radiance
        assert!(sh.coeffs[0][0] > 0.0);
        assert!(sh.coeffs[0][1] > 0.0);
        assert!(sh.coeffs[0][2] > 0.0);
    }

    #[test]
    fn test_eval_sh_irradiance_up_normal() {
        let settings = IblProbeSettings::default();
        let sh = compute_sh_from_procedural(&settings);
        let irr = eval_sh_irradiance(&sh, [0.0, 1.0, 0.0]);
        // Irradiance looking up should be positive and roughly sky-tint weighted
        assert!(irr[0] > 0.0);
        assert!(irr[2] > irr[0]); // blue-biased sky
    }
}
