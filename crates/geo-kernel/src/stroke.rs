//! Digital Sculpting Stroke Dynamics, Radial Symmetry & 3D Vector Displacement (VDM).
//!
//! Provides advanced stroke deposition modes (Continuous Dots, DragRect stamping, DragDot),
//! radial rotational symmetry (1 to 64 segments around arbitrary axes), and native 3D Vector
//! Displacement Mesh (VDM) stamping supporting true undercuts and organic overhangs.

use core_math::Vec3;

/// Stroke deposition mode for digital sculpting brushes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrokeMode {
    /// Standard continuous deposition spaced evenly along the cursor track.
    #[default]
    Dots,
    /// Click-and-drag interactively scales and rotates a single 2D/3D detail stamp.
    DragRect,
    /// Interactively positions a single stamp until the mouse button is released.
    DragDot,
    /// Continuous accumulation over time at cursor position without requiring translation.
    Airbrush,
    /// Anchors the stamp center at mouse down, resizing radius dynamically with drag distance.
    Anchored,
}

/// Principal coordinate axis for rotational operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Axis3D {
    X,
    #[default]
    Y,
    Z,
}

/// Radial rotational symmetry configuration for kaleidoscopic and circular sculpting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadialSymmetry {
    /// When true, brush strokes are duplicated symmetrically around the specified axis.
    pub enabled: bool,
    /// Rotational center axis (X, Y, or Z).
    pub axis: Axis3D,
    /// Multiplicity count of radial repetitions (typically 2 to 64).
    pub count: u32,
    /// Radial origin pivot in object space.
    pub origin: Vec3,
}

impl Default for RadialSymmetry {
    fn default() -> Self {
        Self {
            enabled: false,
            axis: Axis3D::Y,
            count: 6,
            origin: Vec3::ZERO,
        }
    }
}

impl RadialSymmetry {
    /// Creates a new radial symmetry setup with given count and axis.
    pub fn new(axis: Axis3D, count: u32) -> Self {
        Self {
            enabled: true,
            axis,
            count: count.clamp(1, 64),
            origin: Vec3::ZERO,
        }
    }

    /// Computes all $N$ symmetrically rotated hit points and surface normals.
    pub fn transform_hit(&self, hit_point: Vec3, hit_normal: Vec3) -> Vec<(Vec3, Vec3)> {
        if !self.enabled || self.count <= 1 {
            return vec![(hit_point, hit_normal)];
        }

        let n = self.count;
        let mut results = Vec::with_capacity(n as usize);
        let angle_step = std::f32::consts::TAU / n as f32;

        for i in 0..n {
            let theta = i as f32 * angle_step;
            let (sin_t, cos_t) = theta.sin_cos();

            let (rot_p, rot_n) = match self.axis {
                Axis3D::X => {
                    let rel_p = hit_point - self.origin;
                    let p = Vec3::new(
                        rel_p.x,
                        rel_p.y * cos_t - rel_p.z * sin_t,
                        rel_p.y * sin_t + rel_p.z * cos_t,
                    ) + self.origin;
                    let norm = Vec3::new(
                        hit_normal.x,
                        hit_normal.y * cos_t - hit_normal.z * sin_t,
                        hit_normal.y * sin_t + hit_normal.z * cos_t,
                    );
                    (p, norm)
                }
                Axis3D::Y => {
                    let rel_p = hit_point - self.origin;
                    let p = Vec3::new(
                        rel_p.x * cos_t + rel_p.z * sin_t,
                        rel_p.y,
                        -rel_p.x * sin_t + rel_p.z * cos_t,
                    ) + self.origin;
                    let norm = Vec3::new(
                        hit_normal.x * cos_t + hit_normal.z * sin_t,
                        hit_normal.y,
                        -hit_normal.x * sin_t + hit_normal.z * cos_t,
                    );
                    (p, norm)
                }
                Axis3D::Z => {
                    let rel_p = hit_point - self.origin;
                    let p = Vec3::new(
                        rel_p.x * cos_t - rel_p.y * sin_t,
                        rel_p.x * sin_t + rel_p.y * cos_t,
                        rel_p.z,
                    ) + self.origin;
                    let norm = Vec3::new(
                        hit_normal.x * cos_t - hit_normal.y * sin_t,
                        hit_normal.x * sin_t + hit_normal.y * cos_t,
                        hit_normal.z,
                    );
                    (p, norm)
                }
            };
            results.push((rot_p, rot_n.normalize_or_zero()));
        }

        results
    }
}

/// Procedural Vector Displacement Map (VDM) brush presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VdmPreset {
    #[default]
    Horn,
    Scale,
    Ear,
    Crater,
}

impl VdmPreset {
    /// Generates the procedural `VdmStamp` for this preset at `resolution x resolution`.
    #[must_use]
    pub fn build_stamp(self, resolution: usize) -> VdmStamp {
        match self {
            Self::Horn => VdmStamp::preset_horn(resolution),
            Self::Scale => VdmStamp::preset_scale(resolution),
            Self::Ear => VdmStamp::preset_ear(resolution),
            Self::Crater => VdmStamp::preset_crater(resolution),
        }
    }
}

/// A Vector Displacement Mesh (VDM) stamp representation.
/// Unlike standard heightmaps that can only displace along a single scalar normal,
/// VDMs store full 3D displacement vectors $(dx, dy, dz)$ enabling severe overhangs,
/// horns, ears, scales, and undercut crevices.
#[derive(Debug, Clone)]
pub struct VdmStamp {
    pub name: String,
    pub resolution: usize,
    /// 3D displacement vectors stored row-major in tangent space:
    /// X = Tangent, Y = Bitangent, Z = Normal
    pub deltas: Vec<Vec3>,
}

impl VdmStamp {
    /// Creates a new VdmStamp from raw tangent-space vectors.
    pub fn new(name: &str, resolution: usize, deltas: Vec<Vec3>) -> Self {
        assert_eq!(deltas.len(), resolution * resolution);
        Self {
            name: name.to_string(),
            resolution,
            deltas,
        }
    }

    /// Evaluates the 3D displacement at normalized coordinates $(u, v) \in [-1, 1] \times [-1, 1]$.
    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let r = (u * u + v * v).sqrt();
        if r > 1.0 {
            return Vec3::ZERO;
        }

        // Map [-1, 1] to [0, resolution - 1]
        let x = ((u * 0.5 + 0.5) * (self.resolution - 1) as f32)
            .clamp(0.0, (self.resolution - 1) as f32);
        let y = ((v * 0.5 + 0.5) * (self.resolution - 1) as f32)
            .clamp(0.0, (self.resolution - 1) as f32);

        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.resolution - 1);
        let y1 = (y0 + 1).min(self.resolution - 1);

        let fx = x - x0 as f32;
        let fy = y - y0 as f32;

        let d00 = self.deltas[y0 * self.resolution + x0];
        let d10 = self.deltas[y0 * self.resolution + x1];
        let d01 = self.deltas[y1 * self.resolution + x0];
        let d11 = self.deltas[y1 * self.resolution + x1];

        let d0 = d00.lerp(d10, fx);
        let d1 = d01.lerp(d11, fx);
        let disp = d0.lerp(d1, fy);

        // Cosine falloff at perimeter to ensure seamless blending
        let falloff = ((1.0 - r) * std::f32::consts::FRAC_PI_2).sin();
        disp * falloff
    }

    /// Generates a procedural Curved Horn VDM stamp with a pronounced 3D overhang.
    pub fn preset_horn(resolution: usize) -> Self {
        let mut deltas = Vec::with_capacity(resolution * resolution);
        let res_f = (resolution - 1) as f32;

        for y in 0..resolution {
            let v = (y as f32 / res_f) * 2.0 - 1.0;
            for x in 0..resolution {
                let u = (x as f32 / res_f) * 2.0 - 1.0;
                let r = (u * u + v * v).sqrt();
                if r <= 1.0 {
                    let height = (1.0 - r).max(0.0).powf(1.5);
                    // Significant lateral pull (undercut overhang) along positive X
                    let lateral_pull = height * 0.65;
                    deltas.push(Vec3::new(lateral_pull, 0.0, height * 1.2));
                } else {
                    deltas.push(Vec3::ZERO);
                }
            }
        }

        Self::new("Curved Horn (VDM)", resolution, deltas)
    }

    /// Generates a procedural Reptilian Scale VDM stamp.
    pub fn preset_scale(resolution: usize) -> Self {
        let mut deltas = Vec::with_capacity(resolution * resolution);
        let res_f = (resolution - 1) as f32;

        for y in 0..resolution {
            let v = (y as f32 / res_f) * 2.0 - 1.0;
            for x in 0..resolution {
                let u = (x as f32 / res_f) * 2.0 - 1.0;
                let r = (u * u + v * v).sqrt();
                if r <= 1.0 {
                    let base_ridge = (1.0 - u.abs()).max(0.0) * (1.0 - v * 0.5);
                    let undercut = (v * 0.4).clamp(-0.3, 0.3);
                    deltas.push(Vec3::new(0.0, undercut, base_ridge * 0.8));
                } else {
                    deltas.push(Vec3::ZERO);
                }
            }
        }

        Self::new("Dragon Scale (VDM)", resolution, deltas)
    }

    /// Generates a procedural Stylized Ear VDM stamp with helix rim and concha cavity.
    pub fn preset_ear(resolution: usize) -> Self {
        let mut deltas = Vec::with_capacity(resolution * resolution);
        let res_f = (resolution - 1).max(1) as f32;
        for y in 0..resolution {
            let v = (y as f32 / res_f) * 2.0 - 1.0;
            for x in 0..resolution {
                let u = (x as f32 / res_f) * 2.0 - 1.0;
                let r = (u * u * 1.4 + v * v * 0.7).sqrt();
                if r <= 1.0 {
                    let helix = (-((r - 0.75) * 4.5).powi(2)).exp() * 0.75;
                    let concha = -(-((u * 0.8 + 0.1).powi(2) + (v * 0.9).powi(2)) * 5.0).exp() * 0.45;
                    deltas.push(Vec3::new(u * 0.25, v * 0.15, helix + concha));
                } else {
                    deltas.push(Vec3::ZERO);
                }
            }
        }
        Self::new("Stylized Ear (VDM)", resolution, deltas)
    }

    /// Generates a procedural Impact Crater VDM stamp with raised rim and depressed center.
    pub fn preset_crater(resolution: usize) -> Self {
        let mut deltas = Vec::with_capacity(resolution * resolution);
        let res_f = (resolution - 1).max(1) as f32;
        for y in 0..resolution {
            let v = (y as f32 / res_f) * 2.0 - 1.0;
            for x in 0..resolution {
                let u = (x as f32 / res_f) * 2.0 - 1.0;
                let r = (u * u + v * v).sqrt();
                if r <= 1.0 {
                    let rim = (-((r - 0.65) * 5.0).powi(2)).exp() * 0.55;
                    let bowl = -((1.0 - r * 1.4).max(0.0)).powi(2) * 0.75;
                    deltas.push(Vec3::new(u * rim * 0.3, v * rim * 0.3, rim + bowl));
                } else {
                    deltas.push(Vec3::ZERO);
                }
            }
        }
        Self::new("Impact Crater (VDM)", resolution, deltas)
    }
}

impl crate::mesh::Mesh {
    /// Applies a 3D Vector Displacement Mesh (VDM) stamp to the surface at `hit_point`.
    /// Unlike scalar normal displacement, VDM stamps apply full tangent-space 3D displacements
    /// supporting severe undercuts, overhangs, horns, scales, and cavities.
    pub fn apply_vdm_stamp(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        radius: f32,
        strength: f32,
        stamp: &VdmStamp,
    ) -> usize {
        let r = radius.max(0.01);
        let n = hit_normal.normalize_or_zero();
        let t = if n.y.abs() < 0.99 {
            n.cross(Vec3::Y).normalize()
        } else {
            n.cross(Vec3::X).normalize()
        };
        let b = n.cross(t).normalize();

        let mut affected = Vec::new();
        for (vk, v) in &self.vertices {
            let offset = v.position - hit_point;
            let dist = offset.length();
            if dist <= r {
                let unmasked = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
                if unmasked > 1e-4 {
                    affected.push((vk, offset, unmasked));
                }
            }
        }

        let count = affected.len();
        for (vk, offset, unmasked) in affected {
            let u = (offset.dot(t) / r).clamp(-1.0, 1.0);
            let v_coord = (offset.dot(b) / r).clamp(-1.0, 1.0);
            let disp_tangent = stamp.sample(u, v_coord);
            let disp_world = (t * disp_tangent.x + b * disp_tangent.y + n * disp_tangent.z)
                * (strength * unmasked);
            if let Some(v) = self.vertices.get_mut(vk) {
                v.position += disp_world;
            }
        }

        if count > 0 {
            self.update_normals_region(hit_point, r * 1.5);
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_radial_symmetry_transforms() {
        let rad = RadialSymmetry::new(Axis3D::Y, 4);
        let p = Vec3::new(1.0, 0.0, 0.0);
        let n = Vec3::new(1.0, 0.0, 0.0);

        let transformed = rad.transform_hit(p, n);
        assert_eq!(transformed.len(), 4);

        // 0 deg: (1, 0, 0)
        assert!((transformed[0].0.x - 1.0).abs() < 1e-5);
        // 90 deg: (0, 0, -1)
        assert!((transformed[1].0.z + 1.0).abs() < 1e-5);
        // 180 deg: (-1, 0, 0)
        assert!((transformed[2].0.x + 1.0).abs() < 1e-5);
        // 270 deg: (0, 0, 1)
        assert!((transformed[3].0.z - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_vdm_stamp_horn_overhang() {
        let horn = VdmStamp::preset_horn(16);
        assert_eq!(horn.resolution, 16);
        assert_eq!(horn.deltas.len(), 256);

        // Center sample has both positive normal (Z) and positive lateral overhang (X)
        let center_disp = horn.sample(0.0, 0.0);
        assert!(center_disp.z > 0.5);
        assert!(center_disp.x > 0.2); // Proven true 3D vector undercut overhang!

        // Outside perimeter is zero
        let outside = horn.sample(1.2, 1.2);
        assert_eq!(outside, Vec3::ZERO);
    }

    #[test]
    fn test_mesh_apply_vdm_stamp() {
        let mut cube = crate::primitives::Primitives::create_cube(2.0);
        let horn = VdmStamp::preset_horn(16);
        let count = cube.apply_vdm_stamp(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            1.5,
            0.5,
            &horn,
        );
        assert!(count > 0);
    }
}
