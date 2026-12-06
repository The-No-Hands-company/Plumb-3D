//! NEMA Stepper Motor, T-Slot Aluminum Extrusion, DIN-Rail Electronics Enclosure,
//! Extruded Finned Heatsink, and Heatsink Thermal Resistance Calculator (v1.26.0).

use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;
use serde::{Deserialize, Serialize};

const TAU: f32 = std::f32::consts::TAU;

fn add_box_to_mesh(mesh: &mut Mesh, center: Vec3, half: Vec3) {
    let corners = [
        center + Vec3::new(-half.x, -half.y, -half.z),
        center + Vec3::new(half.x, -half.y, -half.z),
        center + Vec3::new(half.x, half.y, -half.z),
        center + Vec3::new(-half.x, half.y, -half.z),
        center + Vec3::new(-half.x, -half.y, half.z),
        center + Vec3::new(half.x, -half.y, half.z),
        center + Vec3::new(half.x, half.y, half.z),
        center + Vec3::new(-half.x, half.y, half.z),
    ];
    let v: Vec<VertexKey> = corners.iter().map(|&p| mesh.add_vertex(p)).collect();
    let _ = mesh.add_face(&[v[0], v[3], v[2], v[1]]);
    let _ = mesh.add_face(&[v[4], v[5], v[6], v[7]]);
    let _ = mesh.add_face(&[v[0], v[1], v[5], v[4]]);
    let _ = mesh.add_face(&[v[2], v[3], v[7], v[6]]);
    let _ = mesh.add_face(&[v[0], v[4], v[7], v[3]]);
    let _ = mesh.add_face(&[v[1], v[2], v[6], v[5]]);
}

fn add_cylinder_y(mesh: &mut Mesh, center: Vec3, radius: f32, height: f32, segs: usize) {
    let segs = segs.clamp(6, 48);
    let half_h = height * 0.5;
    let mut bot = Vec::with_capacity(segs);
    let mut top = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (x, z) = (radius * a.cos(), radius * a.sin());
        bot.push(mesh.add_vertex(center + Vec3::new(x, -half_h, z)));
        top.push(mesh.add_vertex(center + Vec3::new(x, half_h, z)));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let _ = mesh.add_face(&[bot[i], bot[next], top[next], top[i]]);
    }
    let bot_cap: Vec<VertexKey> = bot.iter().copied().rev().collect();
    let _ = mesh.add_face(&bot_cap);
    let _ = mesh.add_face(&top);
}

/// Parameters for a NEMA-style hybrid stepper motor (shaft along +Y).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepperMotorParams {
    pub frame_width: f32,
    pub body_length: f32,
    pub pilot_diameter: f32,
    pub pilot_height: f32,
    pub shaft_diameter: f32,
    pub shaft_length: f32,
}

impl Default for StepperMotorParams {
    fn default() -> Self {
        Self {
            frame_width: 42.3,
            body_length: 40.0,
            pilot_diameter: 22.0,
            pilot_height: 2.0,
            shaft_diameter: 5.0,
            shaft_length: 24.0,
        }
    }
}

/// Generates a NEMA-style stepper motor with front/rear endbells, stator stack, pilot boss, and shaft.
#[must_use]
pub fn generate_stepper_motor(params: &StepperMotorParams) -> Mesh {
    let mut mesh = Mesh::new();
    let fw = params.frame_width.clamp(15.0, 150.0);
    let bl = params.body_length.clamp(15.0, 200.0);
    let pilot_r = (params.pilot_diameter * 0.5).clamp(4.0, fw * 0.45);
    let pilot_h = params.pilot_height.clamp(0.5, 10.0);
    let shaft_r = (params.shaft_diameter * 0.5).clamp(1.0, pilot_r * 0.8);
    let shaft_l = params.shaft_length.clamp(4.0, 100.0);

    let cap_h = (bl * 0.2).clamp(3.0, 16.0);
    let stack_h = (bl - 2.0 * cap_h).max(4.0);

    // Rear endbell
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, cap_h * 0.5, 0.0),
        Vec3::new(fw * 0.5, cap_h * 0.5, fw * 0.5),
    );
    // Slightly inset stator lamination stack
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, cap_h + stack_h * 0.5, 0.0),
        Vec3::new(fw * 0.47, stack_h * 0.5, fw * 0.47),
    );
    // Front endbell
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, bl - cap_h * 0.5, 0.0),
        Vec3::new(fw * 0.5, cap_h * 0.5, fw * 0.5),
    );
    // Circular pilot boss
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, bl + pilot_h * 0.5, 0.0),
        pilot_r,
        pilot_h,
        28,
    );
    // Output shaft
    add_cylinder_y(
        &mut mesh,
        Vec3::new(0.0, bl + pilot_h + shaft_l * 0.5, 0.0),
        shaft_r,
        shaft_l,
        20,
    );
    mesh
}

/// Parameters for a T-slot structural aluminum extrusion profile (2020 / 3030 / 4040).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AluminumExtrusionParams {
    pub profile_size: f32,
    pub length: f32,
    pub slot_width: f32,
    pub core_diameter: f32,
}

impl Default for AluminumExtrusionParams {
    fn default() -> Self {
        Self {
            profile_size: 20.0,
            length: 200.0,
            slot_width: 6.0,
            core_diameter: 8.0,
        }
    }
}

/// Generates a 4-sided T-slot structural aluminum extrusion beam along Y.
#[must_use]
pub fn generate_aluminum_extrusion(params: &AluminumExtrusionParams) -> Mesh {
    let mut mesh = Mesh::new();
    let sz = params.profile_size.clamp(10.0, 120.0);
    let len = params.length.clamp(10.0, 3000.0);
    let slot_w = params.slot_width.clamp(2.0, sz * 0.48);
    let core_r = (params.core_diameter * 0.5).clamp(2.0, sz * 0.35);

    // Central core cylinder
    add_cylinder_y(&mut mesh, Vec3::ZERO, core_r, len, 20);

    // Four corner quadrants forming T-slots on all four faces
    let corner_w = ((sz - slot_w) * 0.5).max(1.5);
    let offset = sz * 0.5 - corner_w * 0.5;
    for sx in [-1.0_f32, 1.0] {
        for sz_dir in [-1.0_f32, 1.0] {
            add_box_to_mesh(
                &mut mesh,
                Vec3::new(sx * offset, 0.0, sz_dir * offset),
                Vec3::new(corner_w * 0.5, len * 0.5, corner_w * 0.5),
            );
            // Diagonal web connecting corner quadrant to center core
            add_box_to_mesh(
                &mut mesh,
                Vec3::new(sx * offset * 0.5, 0.0, sz_dir * offset * 0.5),
                Vec3::new(corner_w * 0.35, len * 0.5, corner_w * 0.35),
            );
        }
    }
    mesh
}

/// Parameters for a stepped DIN-rail industrial electronics enclosure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DinRailEnclosureParams {
    pub width: f32,
    pub depth: f32,
    pub base_height: f32,
    pub upper_height: f32,
    pub terminal_step: f32,
}

impl Default for DinRailEnclosureParams {
    fn default() -> Self {
        Self {
            width: 53.0,
            depth: 90.0,
            base_height: 22.0,
            upper_height: 36.0,
            terminal_step: 16.0,
        }
    }
}

/// Generates a multi-tier DIN-rail industrial controller enclosure with terminal shelves.
#[must_use]
pub fn generate_din_rail_enclosure(params: &DinRailEnclosureParams) -> Mesh {
    let mut mesh = Mesh::new();
    let w = params.width.clamp(17.5, 300.0);
    let d = params.depth.clamp(40.0, 200.0);
    let base_h = params.base_height.clamp(8.0, 80.0);
    let upper_h = params.upper_height.clamp(8.0, 120.0);
    let step = params.terminal_step.clamp(4.0, d * 0.35);

    // Lower terminal base tier
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_h * 0.5, 0.0),
        Vec3::new(w * 0.5, base_h * 0.5, d * 0.5),
    );
    // Mid-body stepped housing
    let mid_d = (d - 2.0 * step).max(12.0);
    let mid_h = upper_h * 0.55;
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_h + mid_h * 0.5, 0.0),
        Vec3::new(w * 0.5, mid_h * 0.5, mid_d * 0.5),
    );
    // Top front faceplate crown
    let top_d = (mid_d * 0.68).max(8.0);
    let top_h = upper_h - mid_h;
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_h + mid_h + top_h * 0.5, 0.0),
        Vec3::new(w * 0.5, top_h * 0.5, top_d * 0.5),
    );
    mesh
}

/// Parameters for an extruded finned aluminum heatsink.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeatSinkExtrusionParams {
    pub width: f32,
    pub length: f32,
    pub base_thickness: f32,
    pub fin_height: f32,
    pub fin_thickness: f32,
    pub fin_count: usize,
}

impl Default for HeatSinkExtrusionParams {
    fn default() -> Self {
        Self {
            width: 60.0,
            length: 80.0,
            base_thickness: 5.0,
            fin_height: 22.0,
            fin_thickness: 1.8,
            fin_count: 9,
        }
    }
}

/// Generates an extruded finned aluminum heatsink with thick thermal spreader base.
#[must_use]
pub fn generate_heat_sink_extrusion(params: &HeatSinkExtrusionParams) -> Mesh {
    let mut mesh = Mesh::new();
    let w = params.width.clamp(10.0, 400.0);
    let len = params.length.clamp(10.0, 500.0);
    let base_t = params.base_thickness.clamp(1.5, 40.0);
    let fin_h = params.fin_height.clamp(3.0, 150.0);
    let count = params.fin_count.clamp(2, 48);
    let fin_t = params.fin_thickness.clamp(0.5, (w / count as f32) * 0.7);

    // Base plate resting on Y = 0
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, base_t * 0.5, 0.0),
        Vec3::new(w * 0.5, base_t * 0.5, len * 0.5),
    );

    let span = (w - fin_t).max(0.0);
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let x = -span * 0.5 + t * span;
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(x, base_t + fin_h * 0.5, 0.0),
            Vec3::new(fin_t * 0.5, fin_h * 0.5, len * 0.5),
        );
    }
    mesh
}

/// Input parameters for semiconductor heatsink thermal resistance sizing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThermalResistanceInput {
    /// Dissipated power (W).
    pub power_watts: f32,
    /// Ambient air temperature (°C).
    pub ambient_temp_c: f32,
    /// Max allowable junction temperature (°C).
    pub max_junction_temp_c: f32,
    /// Junction-to-case thermal resistance R_jc (°C/W).
    pub r_jc_c_per_w: f32,
    /// Case-to-sink TIM thermal resistance R_cs (°C/W).
    pub r_cs_c_per_w: f32,
}

impl Default for ThermalResistanceInput {
    fn default() -> Self {
        Self {
            power_watts: 35.0,
            ambient_temp_c: 35.0,
            max_junction_temp_c: 125.0,
            r_jc_c_per_w: 0.8,
            r_cs_c_per_w: 0.3,
        }
    }
}

/// Output results from heatsink thermal resistance calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThermalResistanceResult {
    pub max_total_r_ja_c_per_w: f32,
    pub max_heatsink_r_sa_c_per_w: f32,
    pub case_temp_at_limit_c: f32,
    pub thermal_budget_c: f32,
}

/// Computes maximum allowable total and heatsink-to-ambient thermal resistance.
#[must_use]
pub fn compute_heatsink_thermal(input: &ThermalResistanceInput) -> ThermalResistanceResult {
    let p = input.power_watts.max(0.1);
    let delta_t = (input.max_junction_temp_c - input.ambient_temp_c).max(1.0);
    let max_r_ja = delta_t / p;
    let max_r_sa = max_r_ja - input.r_jc_c_per_w.max(0.0) - input.r_cs_c_per_w.max(0.0);
    let case_temp = input.max_junction_temp_c - p * input.r_jc_c_per_w.max(0.0);

    ThermalResistanceResult {
        max_total_r_ja_c_per_w: max_r_ja,
        max_heatsink_r_sa_c_per_w: max_r_sa,
        case_temp_at_limit_c: case_temp,
        thermal_budget_c: delta_t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stepper_motor_generates_nonempty_mesh() {
        let mesh = generate_stepper_motor(&StepperMotorParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!(mx.y - mn.y > 60.0);
    }

    #[test]
    fn test_aluminum_extrusion_span_matches_length() {
        let mesh = generate_aluminum_extrusion(&AluminumExtrusionParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.y - mn.y - 200.0).abs() < 1e-3);
    }

    #[test]
    fn test_din_rail_enclosure_generates_nonempty_mesh() {
        let mesh = generate_din_rail_enclosure(&DinRailEnclosureParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_heat_sink_extrusion_generates_nonempty_mesh() {
        let mesh = generate_heat_sink_extrusion(&HeatSinkExtrusionParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.y - mn.y - 27.0).abs() < 1e-3);
    }

    #[test]
    fn test_compute_heatsink_thermal_budget() {
        let res = compute_heatsink_thermal(&ThermalResistanceInput::default());
        assert!((res.thermal_budget_c - 90.0).abs() < 1e-3);
        assert!(res.max_heatsink_r_sa_c_per_w > 1.4 && res.max_heatsink_r_sa_c_per_w < 1.6);
        assert!((res.case_temp_at_limit_c - 97.0).abs() < 1e-3);
    }
}
