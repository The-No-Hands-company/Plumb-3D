//! Helical Compression Spring, Snap Retaining Ring (Circlip), Splined Shaft,
//! and Spring Rate & Wahl Stress Calculator (v1.13.0).

use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

// ─── Helical Compression Spring ───────────────────────────────────────────────

/// Parameters for a helical compression spring.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionSpringParams {
    /// Mean coil diameter (m).
    pub mean_diameter: f32,
    /// Wire diameter (m).
    pub wire_diameter: f32,
    /// Number of active coils.
    pub active_coils: f32,
    /// Free uncompressed height (m).
    pub free_height: f32,
    /// Circumferential segments per coil.
    pub coil_segments: usize,
    /// Radial segments around the wire cross-section.
    pub wire_segments: usize,
}

impl Default for CompressionSpringParams {
    fn default() -> Self {
        Self {
            mean_diameter: 0.30,
            wire_diameter: 0.035,
            active_coils: 6.0,
            free_height: 0.65,
            coil_segments: 24,
            wire_segments: 10,
        }
    }
}

/// Generates a 3D helical compression spring with flattened end coils and capped wire ends.
#[must_use]
pub fn generate_compression_spring(params: &CompressionSpringParams) -> Mesh {
    let mut mesh = Mesh::new();
    let mean_r = (params.mean_diameter * 0.5).max(0.02);
    let wire_r = (params.wire_diameter * 0.5).clamp(0.002, mean_r * 0.45);
    let coils = params.active_coils.clamp(1.0, 40.0);
    let height = params.free_height.max(wire_r * 2.0 * (coils + 1.0));
    let segs_per_coil = params.coil_segments.clamp(8, 64);
    let wire_segs = params.wire_segments.clamp(6, 24);

    let total_steps = ((coils + 1.0) * segs_per_coil as f32).round() as usize;
    let total_steps = total_steps.max(12);
    let dead_frac = 0.5 / (coils + 1.0);

    let mut spine: Vec<Vec3> = Vec::with_capacity(total_steps + 1);
    for i in 0..=total_steps {
        let u = i as f32 / total_steps as f32;
        let theta = u * (coils + 1.0) * TAU;
        // Smoothly flatten pitch in the first and last half-turn (ground/closed ends)
        let y_norm = if u < dead_frac {
            let t = u / dead_frac;
            0.5 * dead_frac * t * t
        } else if u > 1.0 - dead_frac {
            let t = (1.0 - u) / dead_frac;
            1.0 - 0.5 * dead_frac * t * t
        } else {
            u
        };
        let y = (y_norm - 0.5) * height;
        spine.push(Vec3::new(mean_r * theta.cos(), y, mean_r * theta.sin()));
    }

    let mut rings: Vec<Vec<VertexKey>> = Vec::with_capacity(spine.len());
    for (i, &p) in spine.iter().enumerate() {
        let tan = if i == 0 {
            (spine[1] - spine[0]).normalize_or_zero()
        } else if i + 1 == spine.len() {
            (spine[i] - spine[i - 1]).normalize_or_zero()
        } else {
            (spine[i + 1] - spine[i - 1]).normalize_or_zero()
        };
        let up_ref = if tan.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let normal = tan.cross(up_ref).normalize_or_zero();
        let binormal = tan.cross(normal).normalize_or_zero();

        let mut ring = Vec::with_capacity(wire_segs);
        for w in 0..wire_segs {
            let phi = (w as f32 / wire_segs as f32) * TAU;
            let offset = (normal * phi.cos() + binormal * phi.sin()) * wire_r;
            ring.push(mesh.add_vertex(p + offset));
        }
        rings.push(ring);
    }

    for i in 0..(rings.len() - 1) {
        let r0 = &rings[i];
        let r1 = &rings[i + 1];
        for w in 0..wire_segs {
            let wn = (w + 1) % wire_segs;
            let _ = mesh.add_face(&[r0[w], r1[w], r1[wn], r0[wn]]);
        }
    }

    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        let start_cap: Vec<VertexKey> = first.iter().copied().rev().collect();
        let _ = mesh.add_face(&start_cap);
        let _ = mesh.add_face(last);
    }

    mesh.update_normals();
    mesh
}

// ─── Snap Retaining Ring (Circlip) ────────────────────────────────────────────

/// Parameters for a DIN-style C-shaped snap retaining ring (circlip).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetainingRingParams {
    /// Inner shaft/bore diameter (m).
    pub inner_diameter: f32,
    /// Outer diameter (m).
    pub outer_diameter: f32,
    /// Axial ring thickness (m).
    pub thickness: f32,
    /// Opening gap angle in degrees.
    pub gap_angle_deg: f32,
    /// Arc segments along the C-profile.
    pub segments: usize,
}

impl Default for RetainingRingParams {
    fn default() -> Self {
        Self {
            inner_diameter: 0.28,
            outer_diameter: 0.38,
            thickness: 0.025,
            gap_angle_deg: 28.0,
            segments: 40,
        }
    }
}

/// Generates a C-shaped snap retaining ring (circlip) centered at the origin, extruded in Y.
#[must_use]
pub fn generate_retaining_ring(params: &RetainingRingParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_in = (params.inner_diameter * 0.5).max(0.01);
    let r_out = (params.outer_diameter * 0.5).max(r_in + 0.01);
    let half_t = (params.thickness * 0.5).max(0.002);
    let gap_rad = params.gap_angle_deg.clamp(5.0, 90.0).to_radians();
    let segs = params.segments.clamp(12, 96);

    let start_a = gap_rad * 0.5;
    let span = TAU - gap_rad;

    let mut bot_in = Vec::with_capacity(segs + 1);
    let mut bot_out = Vec::with_capacity(segs + 1);
    let mut top_in = Vec::with_capacity(segs + 1);
    let mut top_out = Vec::with_capacity(segs + 1);

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let a = start_a + u * span;
        // Slight taper toward the open tips (authentic circlip stiffness profile)
        let tip_factor = 1.0 - 0.18 * (2.0 * u - 1.0).powi(2);
        let r_local_out = r_in + (r_out - r_in) * tip_factor;
        let (sa, ca) = (a.sin(), a.cos());
        bot_in.push(mesh.add_vertex(Vec3::new(r_in * ca, -half_t, r_in * sa)));
        bot_out.push(mesh.add_vertex(Vec3::new(r_local_out * ca, -half_t, r_local_out * sa)));
        top_in.push(mesh.add_vertex(Vec3::new(r_in * ca, half_t, r_in * sa)));
        top_out.push(mesh.add_vertex(Vec3::new(r_local_out * ca, half_t, r_local_out * sa)));
    }

    for i in 0..segs {
        // Top, bottom, inner wall, outer wall
        let _ = mesh.add_face(&[top_in[i], top_out[i], top_out[i + 1], top_in[i + 1]]);
        let _ = mesh.add_face(&[bot_in[i], bot_in[i + 1], bot_out[i + 1], bot_out[i]]);
        let _ = mesh.add_face(&[bot_in[i], top_in[i], top_in[i + 1], bot_in[i + 1]]);
        let _ = mesh.add_face(&[bot_out[i], bot_out[i + 1], top_out[i + 1], top_out[i]]);
    }

    // End caps at gap
    let _ = mesh.add_face(&[bot_in[0], bot_out[0], top_out[0], top_in[0]]);
    let _ = mesh.add_face(&[bot_in[segs], top_in[segs], top_out[segs], bot_out[segs]]);

    mesh.update_normals();
    mesh
}

// ─── Involute Splined Shaft ───────────────────────────────────────────────────

/// Parameters for a multi-tooth splined drive shaft.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplineShaftParams {
    /// Number of spline teeth around the circumference.
    pub num_splines: usize,
    /// Outer (major) spline diameter (m).
    pub major_diameter: f32,
    /// Root (minor) shaft diameter (m).
    pub minor_diameter: f32,
    /// Total shaft length along Y (m).
    pub length: f32,
}

impl Default for SplineShaftParams {
    fn default() -> Self {
        Self {
            num_splines: 10,
            major_diameter: 0.24,
            minor_diameter: 0.19,
            length: 0.80,
        }
    }
}

/// Generates a capped multi-tooth splined drive shaft centered at origin along Y.
#[must_use]
pub fn generate_spline_shaft(params: &SplineShaftParams) -> Mesh {
    let mut mesh = Mesh::new();
    let n = params.num_splines.clamp(4, 36);
    let r_min = (params.minor_diameter * 0.5).max(0.01);
    let r_maj = (params.major_diameter * 0.5).max(r_min + 0.005);
    let half_l = (params.length * 0.5).max(0.02);

    let mut bot_ring = Vec::with_capacity(n * 4);
    let mut top_ring = Vec::with_capacity(n * 4);

    for i in 0..n {
        let base_a = (i as f32 / n as f32) * TAU;
        let step = TAU / n as f32;
        let samples = [
            (base_a, r_min),
            (base_a + step * 0.18, r_maj),
            (base_a + step * 0.48, r_maj),
            (base_a + step * 0.66, r_min),
        ];
        for (a, r) in samples {
            let (x, z) = (r * a.cos(), r * a.sin());
            bot_ring.push(mesh.add_vertex(Vec3::new(x, -half_l, z)));
            top_ring.push(mesh.add_vertex(Vec3::new(x, half_l, z)));
        }
    }

    let count = bot_ring.len();
    for i in 0..count {
        let next = (i + 1) % count;
        let _ = mesh.add_face(&[bot_ring[i], bot_ring[next], top_ring[next], top_ring[i]]);
    }

    let bot_cap: Vec<VertexKey> = bot_ring.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top_ring);

    mesh.update_normals();
    mesh
}

// ─── Spring Rate & Wahl Stress Calculator ─────────────────────────────────────

/// Engineering input for helical compression spring rate & stress analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpringRateInput {
    /// Mean coil diameter (mm).
    pub mean_diameter_mm: f32,
    /// Wire diameter (mm).
    pub wire_diameter_mm: f32,
    /// Number of active coils.
    pub active_coils: f32,
    /// Shear modulus G (MPa), e.g., 79,300 MPa for music wire steel.
    pub shear_modulus_mpa: f32,
    /// Applied axial working load (N).
    pub working_load_n: f32,
}

impl Default for SpringRateInput {
    fn default() -> Self {
        Self {
            mean_diameter_mm: 24.0,
            wire_diameter_mm: 3.0,
            active_coils: 8.0,
            shear_modulus_mpa: 79_300.0,
            working_load_n: 150.0,
        }
    }
}

/// Output of helical compression spring rate and Wahl-corrected shear stress analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringRateResult {
    pub spring_index: f32,
    pub wahl_factor: f32,
    pub spring_rate_n_per_mm: f32,
    pub deflection_mm: f32,
    pub max_shear_stress_mpa: f32,
    pub solid_height_mm: f32,
}

/// Computes spring rate `k = G * d^4 / (8 * D^3 * n_a)` and Wahl-corrected shear stress.
#[must_use]
pub fn compute_spring_rate(input: &SpringRateInput) -> SpringRateResult {
    let d = input.wire_diameter_mm.max(0.2);
    let cap_d = input.mean_diameter_mm.max(d * 1.5);
    let n_a = input.active_coils.max(1.0);
    let g = input.shear_modulus_mpa.max(1000.0);
    let f = input.working_load_n.max(0.0);

    let c = cap_d / d;
    let wahl = ((4.0 * c - 1.0) / (4.0 * c - 4.0).max(0.25)) + (0.615 / c);
    let k = (g * d.powi(4)) / (8.0 * cap_d.powi(3) * n_a);
    let deflection = if k > 1e-6 { f / k } else { 0.0 };
    let tau_max = wahl * (8.0 * f * cap_d) / (std::f32::consts::PI * d.powi(3));
    let solid_h = d * (n_a + 2.0);

    SpringRateResult {
        spring_index: c,
        wahl_factor: wahl,
        spring_rate_n_per_mm: k,
        deflection_mm: deflection,
        max_shear_stress_mpa: tau_max,
        solid_height_mm: solid_h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_compression_spring_when_default_should_be_non_empty_and_finite() {
        let mesh = generate_compression_spring(&CompressionSpringParams::default());
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.faces.is_empty());
        assert!(mesh.vertices.values().all(|v| v.position.is_finite()));
    }

    #[test]
    fn test_generate_retaining_ring_when_default_should_cap_both_ends() {
        let mesh = generate_retaining_ring(&RetainingRingParams::default());
        assert!(!mesh.vertices.is_empty());
        // 40 segments * 4 faces + 2 end caps = 162 faces
        assert_eq!(mesh.faces.len(), 162);
    }

    #[test]
    fn test_generate_spline_shaft_when_10_teeth_should_have_42_faces() {
        let mesh = generate_spline_shaft(&SplineShaftParams::default());
        // 10 * 4 side quads + 2 end caps = 42 faces
        assert_eq!(mesh.faces.len(), 42);
    }

    #[test]
    fn test_compute_spring_rate_when_standard_steel_should_match_formula() {
        let res = compute_spring_rate(&SpringRateInput::default());
        assert!((res.spring_index - 8.0).abs() < 1e-4);
        // k = 79300 * 81 / (8 * 13824 * 8) = 7.2598 N/mm
        assert!((res.spring_rate_n_per_mm - 7.2598).abs() < 0.05);
        assert!(res.wahl_factor > 1.1 && res.wahl_factor < 1.3);
        assert!(res.max_shear_stress_mpa > 100.0);
    }
}
