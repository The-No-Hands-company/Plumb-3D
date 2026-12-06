//! Conveyor Idler Roller, Robot Gripper Finger, Cylindrical Sensor Bracket,
//! Cable Drag-Chain Link, and Robot Joint Torque Calculator (v1.27.0).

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

fn add_annulus_y(
    mesh: &mut Mesh,
    center: Vec3,
    inner_r: f32,
    outer_r: f32,
    height: f32,
    segs: usize,
) {
    let segs = segs.clamp(8, 64);
    let half_h = height * 0.5;
    let mut ib = Vec::with_capacity(segs);
    let mut it = Vec::with_capacity(segs);
    let mut ob = Vec::with_capacity(segs);
    let mut ot = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        ib.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, -half_h, inner_r * sa)));
        it.push(mesh.add_vertex(center + Vec3::new(inner_r * ca, half_h, inner_r * sa)));
        ob.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, -half_h, outer_r * sa)));
        ot.push(mesh.add_vertex(center + Vec3::new(outer_r * ca, half_h, outer_r * sa)));
    }
    for i in 0..segs {
        let n = (i + 1) % segs;
        let _ = mesh.add_face(&[ob[i], ob[n], ot[n], ot[i]]);
        let _ = mesh.add_face(&[ib[n], ib[i], it[i], it[n]]);
        let _ = mesh.add_face(&[it[i], ot[i], ot[n], it[n]]);
        let _ = mesh.add_face(&[ib[n], ob[n], ob[i], ib[i]]);
    }
}

/// Parameters for a conveyor idler roller with stepped axle stubs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeltConveyorRollerParams {
    pub roller_diameter: f32,
    pub roller_length: f32,
    pub axle_diameter: f32,
    pub axle_extension: f32,
    pub groove_count: usize,
    pub segments: usize,
}

impl Default for BeltConveyorRollerParams {
    fn default() -> Self {
        Self {
            roller_diameter: 50.0,
            roller_length: 220.0,
            axle_diameter: 12.0,
            axle_extension: 25.0,
            groove_count: 2,
            segments: 32,
        }
    }
}

/// Generates a conveyor idler roller with O-ring drive grooves and stepped axle stubs.
#[must_use]
pub fn generate_conveyor_roller(params: &BeltConveyorRollerParams) -> Mesh {
    let mut mesh = Mesh::new();
    let r_outer = (params.roller_diameter * 0.5).clamp(5.0, 200.0);
    let len = params.roller_length.clamp(20.0, 1500.0);
    let axle_r = (params.axle_diameter * 0.5).clamp(2.0, r_outer * 0.65);
    let axle_ext = params.axle_extension.clamp(4.0, 150.0);
    let segs = params.segments.clamp(12, 64);

    // Central axle shaft running full length + extensions
    add_cylinder_y(&mut mesh, Vec3::ZERO, axle_r, len + 2.0 * axle_ext, segs);

    // Segmented roller drum with O-ring groove recesses near ends
    let grooves = params.groove_count.clamp(0, 6);
    if grooves == 0 {
        add_cylinder_y(&mut mesh, Vec3::ZERO, r_outer, len, segs);
        return mesh;
    }

    let groove_w = (len * 0.04).clamp(2.0, 8.0);
    let groove_r = (r_outer - 2.5).max(axle_r + 1.0);
    let margin = (len * 0.12).max(groove_w * 1.5);
    let drum_core_l = len - 2.0 * margin;
    add_cylinder_y(&mut mesh, Vec3::ZERO, r_outer, drum_core_l, segs);

    for side in [-1.0_f32, 1.0] {
        let g_y = side * (drum_core_l * 0.5 + groove_w * 0.5);
        add_cylinder_y(&mut mesh, Vec3::new(0.0, g_y, 0.0), groove_r, groove_w, segs);
        let cap_l = (margin - groove_w).max(2.0);
        let cap_y = side * (drum_core_l * 0.5 + groove_w + cap_l * 0.5);
        add_cylinder_y(&mut mesh, Vec3::new(0.0, cap_y, 0.0), r_outer, cap_l, segs);
    }
    mesh
}

/// Parameters for a parallel-jaw robot gripper finger with serrated grip pad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GripperFingerParams {
    pub finger_length: f32,
    pub finger_width: f32,
    pub finger_thickness: f32,
    pub base_depth: f32,
    pub tooth_count: usize,
}

impl Default for GripperFingerParams {
    fn default() -> Self {
        Self {
            finger_length: 65.0,
            finger_width: 24.0,
            finger_thickness: 10.0,
            base_depth: 22.0,
            tooth_count: 5,
        }
    }
}

/// Generates a parallel-jaw robot gripper finger with mounting foot and serrated jaw teeth.
#[must_use]
pub fn generate_gripper_finger(params: &GripperFingerParams) -> Mesh {
    let mut mesh = Mesh::new();
    let len = params.finger_length.clamp(15.0, 300.0);
    let w = params.finger_width.clamp(6.0, 120.0);
    let t = params.finger_thickness.clamp(3.0, 60.0);
    let base_d = params.base_depth.clamp(t + 4.0, 120.0);
    let teeth = params.tooth_count.clamp(1, 16);

    // Mounting base foot
    let foot_h = (len * 0.25).clamp(6.0, 30.0);
    add_box_to_mesh(
        &mut mesh,
        Vec3::new((base_d - t) * 0.5, foot_h * 0.5, 0.0),
        Vec3::new(base_d * 0.5, foot_h * 0.5, w * 0.5),
    );
    // Vertical finger blade
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, len * 0.5, 0.0),
        Vec3::new(t * 0.5, len * 0.5, w * 0.5),
    );
    // Serrated grip ribs along -X jaw face near tip
    let pad_len = len * 0.45;
    let pitch = pad_len / teeth as f32;
    for i in 0..teeth {
        let y = len - pad_len + (i as f32 + 0.5) * pitch;
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(-t * 0.5 - 1.2, y, 0.0),
            Vec3::new(1.2, pitch * 0.28, w * 0.46),
        );
    }
    mesh
}

/// Parameters for an M12/M18 cylindrical proximity sensor L-bracket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensorBracketParams {
    pub sensor_diameter: f32,
    pub collar_outer_diameter: f32,
    pub bracket_width: f32,
    pub leg_height: f32,
    pub thickness: f32,
}

impl Default for SensorBracketParams {
    fn default() -> Self {
        Self {
            sensor_diameter: 18.0,
            collar_outer_diameter: 30.0,
            bracket_width: 34.0,
            leg_height: 36.0,
            thickness: 4.0,
        }
    }
}

/// Generates an L-shaped cylindrical proximity sensor mounting bracket with collar ring.
#[must_use]
pub fn generate_sensor_bracket(params: &SensorBracketParams) -> Mesh {
    let mut mesh = Mesh::new();
    let bore_r = (params.sensor_diameter * 0.5).clamp(3.0, 60.0);
    let collar_r = (params.collar_outer_diameter * 0.5).clamp(bore_r + 2.5, 100.0);
    let w = params.bracket_width.clamp(collar_r * 2.0, 200.0);
    let leg_h = params.leg_height.clamp(10.0, 200.0);
    let t = params.thickness.clamp(1.5, 20.0);

    // Vertical mounting leg
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, leg_h * 0.5, -collar_r - t * 0.5),
        Vec3::new(w * 0.5, leg_h * 0.5, t * 0.5),
    );
    // Horizontal collar ring at top of leg
    add_annulus_y(
        &mut mesh,
        Vec3::new(0.0, leg_h - t * 0.5, 0.0),
        bore_r,
        collar_r,
        t,
        28,
    );
    // Bridge plate connecting collar to vertical leg
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, leg_h - t * 0.5, -collar_r * 0.5),
        Vec3::new(w * 0.45, t * 0.5, collar_r * 0.5),
    );
    mesh
}

/// Parameters for an articulated CNC/robotics cable drag-chain link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CableDragChainLinkParams {
    pub inner_width: f32,
    pub inner_height: f32,
    pub pitch_length: f32,
    pub wall_thickness: f32,
}

impl Default for CableDragChainLinkParams {
    fn default() -> Self {
        Self {
            inner_width: 38.0,
            inner_height: 25.0,
            pitch_length: 46.0,
            wall_thickness: 4.0,
        }
    }
}

/// Generates an articulated cable drag-chain link with side plates and top/bottom crossbars.
#[must_use]
pub fn generate_cable_chain_link(params: &CableDragChainLinkParams) -> Mesh {
    let mut mesh = Mesh::new();
    let iw = params.inner_width.clamp(10.0, 300.0);
    let ih = params.inner_height.clamp(8.0, 150.0);
    let pitch = params.pitch_length.clamp(15.0, 200.0);
    let t = params.wall_thickness.clamp(1.5, 20.0);

    let total_h = ih + 2.0 * t;
    let side_x = iw * 0.5 + t * 0.5;
    for side in [-1.0_f32, 1.0] {
        add_box_to_mesh(
            &mut mesh,
            Vec3::new(side * side_x, total_h * 0.5, 0.0),
            Vec3::new(t * 0.5, total_h * 0.5, pitch * 0.5),
        );
    }
    // Bottom and top snap-open crossbars
    let bar_z = pitch * 0.34;
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, t * 0.5, 0.0),
        Vec3::new(iw * 0.5, t * 0.5, bar_z * 0.5),
    );
    add_box_to_mesh(
        &mut mesh,
        Vec3::new(0.0, total_h - t * 0.5, 0.0),
        Vec3::new(iw * 0.5, t * 0.5, bar_z * 0.5),
    );
    mesh
}

/// Input parameters for robot arm joint static + dynamic torque calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServoTorqueInput {
    pub arm_length_m: f32,
    pub arm_mass_kg: f32,
    pub payload_mass_kg: f32,
    pub angular_accel_rad_s2: f32,
    pub rated_motor_torque_nm: f32,
}

impl Default for ServoTorqueInput {
    fn default() -> Self {
        Self {
            arm_length_m: 0.45,
            arm_mass_kg: 1.8,
            payload_mass_kg: 2.5,
            angular_accel_rad_s2: 12.0,
            rated_motor_torque_nm: 25.0,
        }
    }
}

/// Output results from robot arm joint torque sizing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServoTorqueResult {
    pub static_gravity_torque_nm: f32,
    pub dynamic_accel_torque_nm: f32,
    pub total_required_torque_nm: f32,
    pub safety_factor: f32,
}

/// Computes static gravity torque, inertial acceleration torque, total torque, and safety factor.
#[must_use]
pub fn compute_robot_arm_torque(input: &ServoTorqueInput) -> ServoTorqueResult {
    const G: f32 = 9.81;
    let l = input.arm_length_m.max(0.01);
    let m_arm = input.arm_mass_kg.max(0.0);
    let m_pay = input.payload_mass_kg.max(0.0);
    let alpha = input.angular_accel_rad_s2.abs();

    let static_nm = G * (m_pay * l + m_arm * l * 0.5);
    let inertia_kg_m2 = m_pay * l * l + (1.0 / 3.0) * m_arm * l * l;
    let dynamic_nm = inertia_kg_m2 * alpha;
    let total_nm = static_nm + dynamic_nm;
    let sf = if total_nm > 1e-6 {
        input.rated_motor_torque_nm.max(0.01) / total_nm
    } else {
        999.0
    };

    ServoTorqueResult {
        static_gravity_torque_nm: static_nm,
        dynamic_accel_torque_nm: dynamic_nm,
        total_required_torque_nm: total_nm,
        safety_factor: sf,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conveyor_roller_generates_nonempty_mesh() {
        let mesh = generate_conveyor_roller(&BeltConveyorRollerParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.y - mn.y - 270.0).abs() < 1e-2);
    }

    #[test]
    fn test_gripper_finger_generates_nonempty_mesh() {
        let mesh = generate_gripper_finger(&GripperFingerParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_sensor_bracket_generates_nonempty_mesh() {
        let mesh = generate_sensor_bracket(&SensorBracketParams::default());
        assert!(!mesh.faces.is_empty());
        assert!(!mesh.vertices.is_empty());
    }

    #[test]
    fn test_cable_chain_link_generates_nonempty_mesh() {
        let mesh = generate_cable_chain_link(&CableDragChainLinkParams::default());
        assert!(!mesh.faces.is_empty());
        let (mn, mx) = mesh.bounding_box();
        assert!((mx.z - mn.z - 46.0).abs() < 1e-3);
    }

    #[test]
    fn test_compute_robot_arm_torque_nominal_case() {
        let res = compute_robot_arm_torque(&ServoTorqueInput::default());
        assert!(res.static_gravity_torque_nm > 14.0 && res.static_gravity_torque_nm < 16.0);
        assert!(res.dynamic_accel_torque_nm > 6.0 && res.dynamic_accel_torque_nm < 9.0);
        assert!(res.total_required_torque_nm > 20.0);
        assert!(res.safety_factor > 1.0);
    }
}
