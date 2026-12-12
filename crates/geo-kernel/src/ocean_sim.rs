//! Ocean wave simulation via summed Gerstner waves.
//!
//! Each Gerstner wave is a trochoidal (cycloid) surface wave that displaces
//! mesh vertices both vertically and horizontally, producing realistic ocean
//! choppy peaks. Foam is estimated from the Jacobian determinant of the
//! horizontal displacement field.

use crate::primitives::create_plane;
use crate::Mesh;

/// Single Gerstner wave component.
#[derive(Debug, Clone)]
pub struct GerstnerWave {
    /// Propagation direction (should be normalised).
    pub direction: [f32; 2],
    /// Peak-to-trough amplitude (metres).
    pub amplitude: f32,
    /// Distance between successive crests (metres).
    pub wavelength: f32,
    /// Steepness Q ∈ [0, 1] — 0 = sine wave, 1 = maximum chop.
    pub steepness: f32,
    /// Phase speed (metres / second).
    pub speed: f32,
}

impl GerstnerWave {
    pub fn new(dir: [f32; 2], amplitude: f32, wavelength: f32, steepness: f32, speed: f32) -> Self {
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
        Self {
            direction: [dir[0] / len, dir[1] / len],
            amplitude,
            wavelength,
            steepness,
            speed,
        }
    }

    fn angular_freq(&self) -> f32 {
        2.0 * std::f32::consts::PI / self.wavelength.max(1e-4)
    }

    fn phase_const(&self) -> f32 {
        self.speed * self.angular_freq()
    }

    /// Displacement of a surface point (x0, z0) at time t.
    pub fn displace(&self, x0: f32, z0: f32, t: f32) -> [f32; 3] {
        let k = self.angular_freq();
        let c = self.phase_const();
        let phase = k * (self.direction[0] * x0 + self.direction[1] * z0) - c * t;
        let q_a = self.steepness * self.amplitude;
        [
            q_a * self.direction[0] * phase.cos(),
            self.amplitude * phase.sin(),
            q_a * self.direction[1] * phase.cos(),
        ]
    }

    /// Jacobian contribution for foam estimation (horizontal divergence term).
    pub fn jacobian_term(&self, x0: f32, z0: f32, t: f32) -> f32 {
        let k = self.angular_freq();
        let c = self.phase_const();
        let phase = k * (self.direction[0] * x0 + self.direction[1] * z0) - c * t;
        self.steepness * k * self.amplitude * phase.sin()
    }
}

/// Global ocean simulation parameters.
#[derive(Debug, Clone)]
pub struct OceanSettings {
    pub waves: Vec<GerstnerWave>,
    /// Number of vertices along each axis.
    pub resolution: u32,
    /// World-space extent of the ocean tile (metres).
    pub scale: f32,
    /// Foam appears where Jacobian < this threshold (0 = disable).
    pub foam_threshold: f32,
}

impl Default for OceanSettings {
    fn default() -> Self {
        Self::calm()
    }
}

impl OceanSettings {
    pub fn calm() -> Self {
        Self {
            waves: vec![
                GerstnerWave::new([1.0, 0.3], 0.08, 6.0, 0.4, 1.2),
                GerstnerWave::new([0.5, 1.0], 0.05, 4.0, 0.3, 0.9),
                GerstnerWave::new([-0.3, 1.0], 0.03, 3.0, 0.2, 0.7),
            ],
            resolution: 64,
            scale: 20.0,
            foam_threshold: 0.0,
        }
    }

    pub fn choppy() -> Self {
        Self {
            waves: vec![
                GerstnerWave::new([1.0, 0.0], 0.4, 10.0, 0.7, 2.0),
                GerstnerWave::new([0.6, 0.8], 0.25, 7.0, 0.6, 1.6),
                GerstnerWave::new([-0.5, 0.9], 0.15, 5.0, 0.5, 1.2),
                GerstnerWave::new([0.2, -1.0], 0.1, 3.5, 0.4, 1.0),
            ],
            resolution: 96,
            scale: 30.0,
            foam_threshold: 0.3,
        }
    }

    pub fn storm() -> Self {
        Self {
            waves: vec![
                GerstnerWave::new([1.0, 0.1], 1.2, 20.0, 0.9, 4.0),
                GerstnerWave::new([0.7, 0.7], 0.7, 14.0, 0.8, 3.0),
                GerstnerWave::new([-0.4, 0.9], 0.4, 9.0, 0.7, 2.0),
                GerstnerWave::new([0.3, -0.9], 0.25, 6.0, 0.6, 1.5),
                GerstnerWave::new([-0.9, 0.3], 0.15, 4.0, 0.5, 1.2),
            ],
            resolution: 128,
            scale: 50.0,
            foam_threshold: 0.5,
        }
    }
}

/// Per-vertex displaced position and foam weight.
#[derive(Debug, Clone)]
pub struct OceanVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub foam: f32,
}

/// Evaluated ocean grid at a fixed time.
#[derive(Debug, Clone)]
pub struct OceanState {
    pub vertices: Vec<OceanVertex>,
    pub resolution: u32,
    pub scale: f32,
    pub time: f32,
}

impl OceanState {
    pub fn new(resolution: u32, scale: f32) -> Self {
        let n = (resolution * resolution) as usize;
        Self {
            vertices: vec![OceanVertex { position: [0.0; 3], normal: [0.0, 1.0, 0.0], foam: 0.0 }; n],
            resolution,
            scale,
            time: 0.0,
        }
    }
}

/// Advance the ocean simulation by `dt` seconds and evaluate displacements.
#[must_use]
pub fn simulate_ocean_step(settings: &OceanSettings, prev_time: f32, dt: f32) -> OceanState {
    let t = prev_time + dt;
    let res = settings.resolution.clamp(4, 512);
    let mut state = OceanState::new(res, settings.scale);
    state.time = t;

    let step = settings.scale / (res - 1) as f32;
    let half = settings.scale * 0.5;

    for zi in 0..res {
        for xi in 0..res {
            let idx = (zi * res + xi) as usize;
            let x0 = xi as f32 * step - half;
            let z0 = zi as f32 * step - half;

            let mut dx = 0.0_f32;
            let mut dy = 0.0_f32;
            let mut dz = 0.0_f32;
            let mut jacobian = 1.0_f32;

            for w in &settings.waves {
                let d = w.displace(x0, z0, t);
                dx += d[0];
                dy += d[1];
                dz += d[2];
                jacobian -= w.jacobian_term(x0, z0, t);
            }

            let foam = if settings.foam_threshold > 0.0 {
                (-(jacobian - settings.foam_threshold)).clamp(0.0, 1.0)
            } else {
                0.0
            };

            state.vertices[idx] = OceanVertex {
                position: [x0 + dx, dy, z0 + dz],
                normal: [0.0, 1.0, 0.0], // refined below
                foam,
            };
        }
    }

    compute_normals(&mut state);
    state
}

fn compute_normals(state: &mut OceanState) {
    let res = state.resolution as usize;
    for zi in 0..res {
        for xi in 0..res {
            let p = state.vertices[zi * res + xi].position;
            let r = if xi + 1 < res { state.vertices[zi * res + xi + 1].position } else { p };
            let u = if zi + 1 < res { state.vertices[(zi + 1) * res + xi].position } else { p };
            let dx = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
            let dz = [u[0] - p[0], u[1] - p[1], u[2] - p[2]];
            let nx = dz[1] * dx[2] - dz[2] * dx[1];
            let ny = dz[2] * dx[0] - dz[0] * dx[2];
            let nz = dz[0] * dx[1] - dz[1] * dx[0];
            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            state.vertices[zi * res + xi].normal = [nx / len, ny / len, nz / len];
        }
    }
}

/// Build a `Mesh` from an evaluated `OceanState` for viewport display.
#[must_use]
pub fn generate_ocean_mesh(state: &OceanState) -> Mesh {
    let res = state.resolution;
    let mut mesh = create_plane(state.scale, state.scale, res - 1, res - 1);
    let verts: Vec<_> = mesh.vertices.keys().collect();
    for (i, vk) in verts.into_iter().enumerate() {
        if i < state.vertices.len() {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                let ov = &state.vertices[i];
                v.position = core_math::Vec3::new(ov.position[0], ov.position[1], ov.position[2]);
            }
        }
    }
    mesh
}
