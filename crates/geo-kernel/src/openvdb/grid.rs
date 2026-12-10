//! Sparse Hierarchical OpenVDB Grid Representation & Volumetric Ray Marching.

use core_math::Vec3;
use std::collections::{HashMap, HashSet};

pub const BRICK_DIM: usize = 8;
pub const BRICK_SIZE: usize = BRICK_DIM * BRICK_DIM * BRICK_DIM; // 512 voxels

/// Classification of the scalar data stored in the volumetric grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdbGridType {
    /// Density volume (fog, smoke, fire, absorption values $\ge 0$).
    Density,
    /// Narrow-band Signed Distance Field ($\phi < 0$ inside, $\phi > 0$ outside).
    LevelSetSdf,
}

/// An 8x8x8 sparse leaf voxel brick in the OpenVDB tree.
#[derive(Debug, Clone, PartialEq)]
pub struct VdbLeafBrick {
    pub values: [f32; BRICK_SIZE],
}

impl Default for VdbLeafBrick {
    fn default() -> Self {
        Self {
            values: [0.0; BRICK_SIZE],
        }
    }
}

impl VdbLeafBrick {
    /// Creates a leaf brick initialized with a constant fill value.
    pub fn with_value(val: f32) -> Self {
        Self {
            values: [val; BRICK_SIZE],
        }
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> f32 {
        if x < BRICK_DIM && y < BRICK_DIM && z < BRICK_DIM {
            self.values[x + y * BRICK_DIM + z * BRICK_DIM * BRICK_DIM]
        } else {
            0.0
        }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, val: f32) {
        if x < BRICK_DIM && y < BRICK_DIM && z < BRICK_DIM {
            self.values[x + y * BRICK_DIM + z * BRICK_DIM * BRICK_DIM] = val;
        }
    }
}

/// Sparse Hierarchical OpenVDB Volumetric Grid.
#[derive(Debug, Clone, PartialEq)]
pub struct VdbGrid {
    pub name: String,
    pub grid_type: VdbGridType,
    pub voxel_size: f32,
    pub background_value: f32,
    pub bricks: HashMap<(i32, i32, i32), VdbLeafBrick>,
    pub dirty_bricks: HashSet<(i32, i32, i32)>,
}

impl Default for VdbGrid {
    fn default() -> Self {
        Self {
            name: "DensityVolume".to_string(),
            grid_type: VdbGridType::Density,
            voxel_size: 0.1,
            background_value: 0.0,
            bricks: HashMap::new(),
            dirty_bricks: HashSet::new(),
        }
    }
}

impl VdbGrid {
    /// Creates a new empty grid with the given name and voxel size.
    pub fn new(name: impl Into<String>, voxel_size: f32) -> Self {
        Self {
            name: name.into(),
            grid_type: VdbGridType::Density,
            voxel_size: voxel_size.max(0.001),
            background_value: 0.0,
            bricks: HashMap::new(),
            dirty_bricks: HashSet::new(),
        }
    }

    /// Creates a new level-set signed distance field grid with narrow-band background value.
    pub fn new_level_set(name: impl Into<String>, voxel_size: f32, half_width_voxels: f32) -> Self {
        let vs = voxel_size.max(0.001);
        Self {
            name: name.into(),
            grid_type: VdbGridType::LevelSetSdf,
            voxel_size: vs,
            background_value: half_width_voxels * vs,
            bricks: HashMap::new(),
            dirty_bricks: HashSet::new(),
        }
    }

    /// Sets the voxel value at discrete integer grid coordinate (gx, gy, gz) and marks
    /// the owning brick (and any adjacent boundary-sharing bricks) dirty for incremental meshing.
    pub fn set_grid_voxel(&mut self, gx: i32, gy: i32, gz: i32, val: f32) {
        let bx = gx.div_euclid(BRICK_DIM as i32);
        let by = gy.div_euclid(BRICK_DIM as i32);
        let bz = gz.div_euclid(BRICK_DIM as i32);

        let lx = gx.rem_euclid(BRICK_DIM as i32) as usize;
        let ly = gy.rem_euclid(BRICK_DIM as i32) as usize;
        let lz = gz.rem_euclid(BRICK_DIM as i32) as usize;

        let bg = self.background_value;
        let brick = self
            .bricks
            .entry((bx, by, bz))
            .or_insert_with(|| VdbLeafBrick::with_value(bg));
        brick.set(lx, ly, lz, val);

        self.dirty_bricks.insert((bx, by, bz));
        if lx == 0 {
            self.dirty_bricks.insert((bx - 1, by, bz));
        }
        if ly == 0 {
            self.dirty_bricks.insert((bx, by - 1, bz));
        }
        if lz == 0 {
            self.dirty_bricks.insert((bx, by, bz - 1));
        }
        if lx == 0 && ly == 0 {
            self.dirty_bricks.insert((bx - 1, by - 1, bz));
        }
        if lx == 0 && lz == 0 {
            self.dirty_bricks.insert((bx - 1, by, bz - 1));
        }
        if ly == 0 && lz == 0 {
            self.dirty_bricks.insert((bx, by - 1, bz - 1));
        }
        if lx == 0 && ly == 0 && lz == 0 {
            self.dirty_bricks.insert((bx - 1, by - 1, bz - 1));
        }
    }

    /// Drains and returns all dirty brick coordinates currently marked for incremental re-meshing.
    pub fn take_dirty_bricks(&mut self) -> Vec<(i32, i32, i32)> {
        self.dirty_bricks.drain().collect()
    }

    /// Gets the voxel value at discrete grid coordinate (gx, gy, gz).
    pub fn get_grid_voxel(&self, gx: i32, gy: i32, gz: i32) -> f32 {
        let bx = gx.div_euclid(BRICK_DIM as i32);
        let by = gy.div_euclid(BRICK_DIM as i32);
        let bz = gz.div_euclid(BRICK_DIM as i32);

        if let Some(brick) = self.bricks.get(&(bx, by, bz)) {
            let lx = gx.rem_euclid(BRICK_DIM as i32) as usize;
            let ly = gy.rem_euclid(BRICK_DIM as i32) as usize;
            let lz = gz.rem_euclid(BRICK_DIM as i32) as usize;
            brick.get(lx, ly, lz)
        } else {
            self.background_value
        }
    }

    /// Continuous world-space trilinear interpolation of the scalar field.
    pub fn sample_density(&self, world_pos: Vec3) -> f32 {
        let gx = world_pos.x / self.voxel_size;
        let gy = world_pos.y / self.voxel_size;
        let gz = world_pos.z / self.voxel_size;

        let x0 = gx.floor() as i32;
        let y0 = gy.floor() as i32;
        let z0 = gz.floor() as i32;

        let fx = gx - x0 as f32;
        let fy = gy - y0 as f32;
        let fz = gz - z0 as f32;

        let c000 = self.get_grid_voxel(x0, y0, z0);
        let c100 = self.get_grid_voxel(x0 + 1, y0, z0);
        let c010 = self.get_grid_voxel(x0, y0 + 1, z0);
        let c110 = self.get_grid_voxel(x0 + 1, y0 + 1, z0);
        let c001 = self.get_grid_voxel(x0, y0, z0 + 1);
        let c101 = self.get_grid_voxel(x0 + 1, y0, z0 + 1);
        let c011 = self.get_grid_voxel(x0, y0 + 1, z0 + 1);
        let c111 = self.get_grid_voxel(x0 + 1, y0 + 1, z0 + 1);

        let c00 = c000 * (1.0 - fx) + c100 * fx;
        let c01 = c001 * (1.0 - fx) + c101 * fx;
        let c10 = c010 * (1.0 - fx) + c110 * fx;
        let c11 = c011 * (1.0 - fx) + c111 * fx;

        let c0 = c00 * (1.0 - fy) + c10 * fy;
        let c1 = c01 * (1.0 - fy) + c11 * fy;

        c0 * (1.0 - fz) + c1 * fz
    }

    /// Central-difference spatial gradient vector $\nabla \phi$.
    pub fn sample_gradient(&self, pos: Vec3) -> Vec3 {
        let h = self.voxel_size;
        let dx = self.sample_density(pos + Vec3::new(h, 0.0, 0.0))
            - self.sample_density(pos - Vec3::new(h, 0.0, 0.0));
        let dy = self.sample_density(pos + Vec3::new(0.0, h, 0.0))
            - self.sample_density(pos - Vec3::new(0.0, h, 0.0));
        let dz = self.sample_density(pos + Vec3::new(0.0, 0.0, h))
            - self.sample_density(pos - Vec3::new(0.0, 0.0, h));

        Vec3::new(dx, dy, dz) / (2.0 * h)
    }

    /// Number of active 8x8x8 voxel bricks stored in the sparse grid.
    pub fn active_brick_count(&self) -> usize {
        self.bricks.len()
    }

    /// Total number of voxels stored across all active bricks.
    pub fn active_voxel_count(&self) -> usize {
        self.bricks.len() * BRICK_SIZE
    }

    /// Computes the axis-aligned bounding box enclosing all active bricks in world coordinates.
    pub fn world_bounds(&self) -> (Vec3, Vec3) {
        if self.bricks.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }

        let mut min_b = (i32::MAX, i32::MAX, i32::MAX);
        let mut max_b = (i32::MIN, i32::MIN, i32::MIN);

        for &(bx, by, bz) in self.bricks.keys() {
            min_b.0 = min_b.0.min(bx);
            min_b.1 = min_b.1.min(by);
            min_b.2 = min_b.2.min(bz);

            max_b.0 = max_b.0.max(bx + 1);
            max_b.1 = max_b.1.max(by + 1);
            max_b.2 = max_b.2.max(bz + 1);
        }

        let step = self.voxel_size * BRICK_DIM as f32;
        let min_pos = Vec3::new(
            min_b.0 as f32 * step,
            min_b.1 as f32 * step,
            min_b.2 as f32 * step,
        );
        let max_pos = Vec3::new(
            max_b.0 as f32 * step,
            max_b.1 as f32 * step,
            max_b.2 as f32 * step,
        );

        (min_pos, max_pos)
    }

    /// Volumetric ray marching evaluating the Beer-Lambert extinction law.
    pub fn march_ray(
        &self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        step_size: f32,
        max_dist: f32,
        absorption_sigma: f32,
        light_dir: Vec3,
        light_color: Vec3,
    ) -> VolumetricSample {
        let mut t = 0.0;
        let mut transmittance = 1.0f32;
        let mut inscatter_radiance = Vec3::ZERO;
        let dir = ray_dir.normalize();
        let l_dir = light_dir.normalize();

        while t < max_dist && transmittance > 0.005 {
            let p = ray_origin + dir * t;
            let density = self.sample_density(p);

            if density > 1e-4 {
                // Secondary shadow ray towards light
                let mut shadow_tau = 0.0f32;
                let shadow_steps = 4;
                let shadow_step = self.voxel_size * 2.0;
                for s in 1..=shadow_steps {
                    let sp = p + l_dir * (s as f32 * shadow_step);
                    shadow_tau += self.sample_density(sp) * shadow_step;
                }
                let light_transmittance = (-shadow_tau * absorption_sigma).exp();

                // Step optical depth and Beer-Lambert attenuation
                let step_optical_depth = density * step_size * absorption_sigma;
                let step_transmittance = (-step_optical_depth).exp();

                // In-scattered light accumulated along the segment
                let scatter =
                    light_color * (density * light_transmittance * (1.0 - step_transmittance));
                inscatter_radiance += scatter * transmittance;
                transmittance *= step_transmittance;
            }

            t += step_size;
        }

        VolumetricSample {
            transmittance,
            inscatter_radiance,
        }
    }
}

/// Result of volumetric ray marching through participating media.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumetricSample {
    /// Final beam transmittance $T \in [0, 1]$.
    pub transmittance: f32,
    /// Total in-scattered light radiance reaching the eye.
    pub inscatter_radiance: Vec3,
}

/// Procedural Volumetric Generators.
pub struct VolumeGenerators;

impl VolumeGenerators {
    /// Generates atmospheric ground fog with exponential height falloff.
    pub fn create_ground_fog(
        radius: f32,
        height: f32,
        base_density: f32,
        voxel_size: f32,
    ) -> VdbGrid {
        let mut grid = VdbGrid::new("GroundFog", voxel_size);
        let steps_r = (radius / voxel_size).ceil() as i32;
        let steps_h = (height / voxel_size).ceil() as i32;

        for gx in -steps_r..=steps_r {
            for gz in -steps_r..=steps_r {
                let dist_xz = ((gx * gx + gz * gz) as f32).sqrt() * voxel_size;
                if dist_xz <= radius {
                    let radial_falloff = (1.0 - dist_xz / radius).max(0.0);
                    for gy in 0..=steps_h {
                        let y = gy as f32 * voxel_size;
                        let height_falloff = (-y / (height * 0.5 + 0.01)).exp();
                        let d = base_density * radial_falloff * height_falloff;
                        if d > 1e-4 {
                            grid.set_grid_voxel(gx, gy, gz, d);
                        }
                    }
                }
            }
        }
        grid
    }

    /// Generates a procedural cumulus puff cloud volume.
    pub fn create_cumulus_cloud(
        center: Vec3,
        radius: f32,
        density: f32,
        voxel_size: f32,
    ) -> VdbGrid {
        let mut grid = VdbGrid::new("CumulusCloud", voxel_size);
        let steps = (radius / voxel_size).ceil() as i32;

        let cx = (center.x / voxel_size) as i32;
        let cy = (center.y / voxel_size) as i32;
        let cz = (center.z / voxel_size) as i32;

        for dx in -steps..=steps {
            for dy in -steps..=steps {
                for dz in -steps..=steps {
                    let dist = ((dx * dx + dy * dy + dz * dz) as f32).sqrt() * voxel_size;
                    if dist <= radius {
                        let sphere_falloff = 1.0 - (dist / radius);
                        let freq = 1.5 / radius;
                        let noise = ((dx as f32 * freq).sin()
                            * (dy as f32 * freq).cos()
                            * (dz as f32 * freq).sin())
                        .abs();
                        let d = density * sphere_falloff * (0.6 + 0.4 * noise);
                        if d > 1e-4 {
                            grid.set_grid_voxel(cx + dx, cy + dy, cz + dz, d);
                        }
                    }
                }
            }
        }
        grid
    }
}
