use core_math::{vec3, Vec3};
use serde::{Deserialize, Serialize};

// ── Effectors ─────────────────────────────────────────────────────────────────

/// Force field applied to all in-range particles each simulation step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParticleEffectorKind {
    /// Uniform gravitational pull (world-space direction + strength).
    Gravity { direction: [f32; 3], strength: f32 },
    /// Constant wind force in a fixed direction.
    Wind { direction: [f32; 3], strength: f32 },
    /// Domain-space turbulence noise that perturbs velocity.
    Turbulence { strength: f32, scale: f32, seed: u32 },
    /// Vortex rotation around an axis through the effector position.
    Vortex { axis: [f32; 3], strength: f32 },
    /// Point attractor / repulsor.
    Force { strength: f32 },
    /// Drag (velocity damping).
    Drag { coefficient: f32 },
}

/// A force field placed in the scene at a given world position.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticleEffector {
    pub kind: ParticleEffectorKind,
    /// World position of the effector (for proximity-based effects).
    pub position: [f32; 3],
    /// Radius of influence (0 = infinite).
    pub radius: f32,
}

// ── Emitter ───────────────────────────────────────────────────────────────────

/// Shape from which new particles are spawned.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum EmitterShape {
    #[default]
    Point,
    Sphere { radius: f32 },
    Disc { radius: f32 },
    Box { half_extents: [f32; 3] },
}

/// Configuration for a particle emitter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticleEmitter {
    pub position: [f32; 3],
    pub shape: EmitterShape,
    /// Particles spawned per second.
    pub rate: f32,
    /// Particle lifetime range [min, max] in seconds.
    pub lifetime_range: [f32; 2],
    /// Initial speed range [min, max] in world units/sec.
    pub speed_range: [f32; 2],
    /// Half-angle spread cone around emit_direction (radians).
    pub spread_angle: f32,
    /// Primary emission direction (normalised).
    pub emit_direction: [f32; 3],
    /// Initial particle size.
    pub size: f32,
    /// Start/end simulation time (seconds); 0.0 = always active.
    pub start_time: f32,
    pub end_time: f32,
    /// Random seed.
    pub seed: u32,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            shape: EmitterShape::default(),
            rate: 20.0,
            lifetime_range: [2.0, 4.0],
            speed_range: [1.0, 3.0],
            spread_angle: 0.3,
            emit_direction: [0.0, 1.0, 0.0],
            size: 0.05,
            start_time: 0.0,
            end_time: 0.0,
            seed: 0,
        }
    }
}

// ── Particle ──────────────────────────────────────────────────────────────────

/// A single live particle.
#[derive(Debug, Clone)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    /// Age in seconds.
    pub age: f32,
    /// Total lifetime in seconds.
    pub lifetime: f32,
    pub size: f32,
    pub color: [f32; 4],
}

impl Particle {
    #[must_use]
    pub fn normalized_age(&self) -> f32 {
        (self.age / self.lifetime.max(1e-6)).clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.age < self.lifetime
    }
}

// ── System ────────────────────────────────────────────────────────────────────

/// A fully self-contained particle system (emitter + live particles + effectors).
#[derive(Debug, Clone, Default)]
pub struct ParticleSystem {
    pub emitter: ParticleEmitter,
    pub particles: Vec<Particle>,
    pub effectors: Vec<ParticleEffector>,
    /// Global gravity applied to every particle [x, y, z].
    pub gravity: Vec3,
    /// Accumulated sub-frame spawn debt.
    spawn_debt: f32,
    /// Internal RNG state (xorshift32).
    rng: u32,
    pub current_time: f32,
}

impl ParticleSystem {
    pub fn new(emitter: ParticleEmitter) -> Self {
        let seed = emitter.seed.max(1);
        Self {
            rng: seed,
            gravity: vec3(0.0, -9.81, 0.0),
            emitter,
            ..Default::default()
        }
    }

    pub fn reset(&mut self) {
        self.particles.clear();
        self.spawn_debt = 0.0;
        self.current_time = 0.0;
        self.rng = self.emitter.seed.max(1);
    }

    /// Advances the simulation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.current_time += dt;
        let t = self.current_time;
        let emitter_active = self.emitter.end_time <= 0.0
            || (t >= self.emitter.start_time && t <= self.emitter.end_time);

        // ── Spawn new particles ───────────────────────────────────────────────
        if emitter_active {
            self.spawn_debt += self.emitter.rate * dt;
            while self.spawn_debt >= 1.0 {
                self.spawn_debt -= 1.0;
                let p = self.spawn_particle();
                self.particles.push(p);
            }
        }

        // ── Integrate + kill ─────────────────────────────────────────────────
        let gravity = self.gravity;
        let effectors: Vec<_> = self.effectors.clone();
        for particle in &mut self.particles {
            particle.age += dt;
            if !particle.is_alive() {
                continue;
            }

            let mut force = gravity;
            for eff in &effectors {
                force += compute_effector_force(eff, particle, dt);
            }

            particle.velocity += force * dt;
            particle.position += particle.velocity * dt;
        }

        self.particles.retain(Particle::is_alive);
    }

    fn spawn_particle(&mut self) -> Particle {
        let pos_offset = self.rand_emitter_offset();
        let velocity = self.rand_velocity();
        let lifetime = self.rand_range(self.emitter.lifetime_range[0], self.emitter.lifetime_range[1]);

        Particle {
            position: vec3(
                self.emitter.position[0] + pos_offset[0],
                self.emitter.position[1] + pos_offset[1],
                self.emitter.position[2] + pos_offset[2],
            ),
            velocity,
            age: 0.0,
            lifetime,
            size: self.emitter.size,
            color: [1.0, 1.0, 1.0, 1.0],
        }
    }

    fn rand_emitter_offset(&mut self) -> [f32; 3] {
        // Clone shape data to release the immutable borrow before calling rand_f32 (&mut self).
        let shape = self.emitter.shape.clone();
        match shape {
            EmitterShape::Point => [0.0; 3],
            EmitterShape::Sphere { radius } => {
                let theta = self.rand_f32() * std::f32::consts::TAU;
                let phi = (self.rand_f32() * 2.0 - 1.0).acos();
                let (st, ct) = theta.sin_cos();
                let sp = phi.sin();
                let sr = self.rand_f32().cbrt() * radius;
                [sr * sp * ct, sr * sp * st, sr * phi.cos()]
            }
            EmitterShape::Disc { radius } => {
                let r = radius * self.rand_f32().sqrt();
                let theta = self.rand_f32() * std::f32::consts::TAU;
                let (s, c) = theta.sin_cos();
                [r * c, 0.0, r * s]
            }
            EmitterShape::Box { half_extents: he } => [
                (self.rand_f32() * 2.0 - 1.0) * he[0],
                (self.rand_f32() * 2.0 - 1.0) * he[1],
                (self.rand_f32() * 2.0 - 1.0) * he[2],
            ],
        }
    }

    fn rand_velocity(&mut self) -> Vec3 {
        let speed = self.rand_range(self.emitter.speed_range[0], self.emitter.speed_range[1]);
        let dir = self.emitter.emit_direction;
        let spread = self.emitter.spread_angle;

        // Perturb direction within spread cone
        let phi = self.rand_f32() * std::f32::consts::TAU;
        let cos_max = spread.cos();
        let cos_theta = 1.0 - self.rand_f32() * (1.0 - cos_max);
        let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
        let (sp, cp) = phi.sin_cos();

        // Build local basis from dir
        let base = vec3(dir[0], dir[1], dir[2]);
        let perp = if base.x.abs() < 0.9 { vec3(1.0, 0.0, 0.0) } else { vec3(0.0, 1.0, 0.0) };
        let right = base.cross(perp).normalize();
        let up = base.cross(right).normalize();

        (base * cos_theta + right * (sin_theta * cp) + up * (sin_theta * sp)) * speed
    }

    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.rand_f32() * (hi - lo)
    }

    fn rand_f32(&mut self) -> f32 {
        // xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as f32) / (u32::MAX as f32)
    }
}

fn compute_effector_force(eff: &ParticleEffector, p: &Particle, _dt: f32) -> Vec3 {
    let ep = vec3(eff.position[0], eff.position[1], eff.position[2]);
    let delta = p.position - ep;
    let dist = delta.length();
    if eff.radius > 0.0 && dist > eff.radius {
        return Vec3::ZERO;
    }

    match &eff.kind {
        ParticleEffectorKind::Gravity { direction, strength } => {
            vec3(direction[0], direction[1], direction[2]) * (*strength)
        }
        ParticleEffectorKind::Wind { direction, strength } => {
            vec3(direction[0], direction[1], direction[2]) * (*strength)
        }
        ParticleEffectorKind::Turbulence { strength, scale, .. } => {
            // Simple pseudo-noise turbulence using sin-based hash
            let px = (p.position.x * scale).sin() * 127.1;
            let py = (p.position.y * scale).sin() * 311.7;
            let pz = (p.position.z * scale).sin() * 74.7;
            let nx = (px.sin() + py.cos()).sin() * 2.0 - 1.0;
            let ny = (py.sin() + pz.cos()).sin() * 2.0 - 1.0;
            let nz = (pz.sin() + px.cos()).sin() * 2.0 - 1.0;
            vec3(nx, ny, nz) * (*strength)
        }
        ParticleEffectorKind::Vortex { axis, strength } => {
            let ax = vec3(axis[0], axis[1], axis[2]).normalize();
            ax.cross(delta.normalize()) * (*strength)
        }
        ParticleEffectorKind::Force { strength } => {
            if dist < 1e-6 {
                Vec3::ZERO
            } else {
                (ep - p.position).normalize() * (*strength)
            }
        }
        ParticleEffectorKind::Drag { coefficient } => {
            -p.velocity * (*coefficient)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_particle_system_step_spawns_particles() {
        let mut sys = ParticleSystem::new(ParticleEmitter { rate: 100.0, ..Default::default() });
        sys.gravity = Vec3::ZERO;
        sys.step(1.0);
        assert!(!sys.particles.is_empty(), "should have spawned particles");
    }

    #[test]
    fn test_particle_lifetime_expires() {
        let mut sys = ParticleSystem::new(ParticleEmitter {
            rate: 100.0,
            lifetime_range: [0.1, 0.1],
            ..Default::default()
        });
        sys.gravity = Vec3::ZERO;
        sys.step(0.05);
        let initial = sys.particles.len();
        sys.step(0.2); // age > lifetime → all dead
        assert!(sys.particles.len() <= initial, "dead particles should be removed");
    }

    #[test]
    fn test_particle_normalized_age() {
        let p = Particle {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            age: 1.0,
            lifetime: 2.0,
            size: 0.05,
            color: [1.0; 4],
        };
        assert!((p.normalized_age() - 0.5).abs() < 1e-5);
    }
}
