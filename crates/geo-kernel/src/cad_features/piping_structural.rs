//! Helical Threads/Springs, Structural Weldment Beams, Pipe Elbows & Bolted Flanges.

use super::fasteners::{build_solid_prism, regular_polygon_ring};
use crate::loose_parts::merge_meshes;
use crate::mesh::Mesh;
use core_math::Vec3;
use serde::{Deserialize, Serialize};

/// Shared helper: builds a watertight hollow extruded tube from `outer` and `inner` 2D `(x, z)` rings.
pub(crate) fn build_hollow_tube_rings(
    outer: &[(f32, f32)],
    inner: &[(f32, f32)],
    half_len: f32,
) -> Mesh {
    let mut mesh = Mesh::new();
    let n = outer.len().min(inner.len());
    if n < 3 {
        return mesh;
    }

    let ob: Vec<_> = outer
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, -half_len, z)))
        .collect();
    let ot: Vec<_> = outer
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, half_len, z)))
        .collect();
    let ib: Vec<_> = inner
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, -half_len, z)))
        .collect();
    let it: Vec<_> = inner
        .iter()
        .take(n)
        .map(|&(x, z)| mesh.add_vertex(Vec3::new(x, half_len, z)))
        .collect();

    for i in 0..n {
        let j = (i + 1) % n;
        let _ = mesh.add_face(&[ob[i], ob[j], ot[j], ot[i]]);
        let _ = mesh.add_face(&[ib[i], it[i], it[j], ib[j]]);
        let _ = mesh.add_face(&[ot[i], ot[j], it[j], it[i]]);
        let _ = mesh.add_face(&[ob[i], ib[i], ib[j], ob[j]]);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

fn extrude_polygon_y(poly_xz: &[(f32, f32)], half_len: f32) -> Mesh {
    build_solid_prism(poly_xz, -half_len, half_len)
}

/// Cross-section profile for helical springs and screw threads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelixProfile {
    CircularCoil,
    MetricVThread,
    SquareThread,
}

/// Parameters for generating a 3D helical spring or screw thread solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelixParams {
    pub major_radius: f32,
    pub section_radius: f32,
    pub pitch: f32,
    pub turns: f32,
    pub segments_per_turn: usize,
    pub profile: HelixProfile,
    pub left_handed: bool,
}

impl Default for HelixParams {
    fn default() -> Self {
        Self {
            major_radius: 0.4,
            section_radius: 0.06,
            pitch: 0.22,
            turns: 5.0,
            segments_per_turn: 24,
            profile: HelixProfile::CircularCoil,
            left_handed: false,
        }
    }
}

/// Generates a watertight 3D helical coil spring or screw thread solid.
pub fn generate_helix_solid(params: &HelixParams) -> Mesh {
    let major_r = params.major_radius.max(0.02);
    let sec_r = params.section_radius.max(0.005);
    let pitch = params.pitch.max(sec_r * 2.1);
    let turns = params.turns.clamp(0.25, 40.0);
    let seg_per_turn = params.segments_per_turn.clamp(8, 64);
    let total_steps = ((turns * seg_per_turn as f32).round() as usize).max(4);
    let hand_sign = if params.left_handed { -1.0 } else { 1.0 };

    let ring_pts: Vec<(f32, f32)> = match params.profile {
        HelixProfile::CircularCoil => {
            let n = 12;
            (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32) / (n as f32);
                    (a.cos() * sec_r, a.sin() * sec_r)
                })
                .collect()
        }
        HelixProfile::MetricVThread => vec![
            (-sec_r * 0.6, -sec_r * 0.85),
            (sec_r * 0.9, -sec_r * 0.12),
            (sec_r * 0.9, sec_r * 0.12),
            (-sec_r * 0.6, sec_r * 0.85),
        ],
        HelixProfile::SquareThread => vec![
            (-sec_r, -sec_r * 0.75),
            (sec_r, -sec_r * 0.75),
            (sec_r, sec_r * 0.75),
            (-sec_r, sec_r * 0.75),
        ],
    };

    let ring_len = ring_pts.len();
    let mut mesh = Mesh::new();
    let mut rings = Vec::with_capacity(total_steps + 1);

    for step in 0..=total_steps {
        let t = step as f32 / seg_per_turn as f32;
        let theta = hand_sign * t * std::f32::consts::TAU;
        let y = t * pitch;
        let radial = Vec3::new(theta.cos(), 0.0, theta.sin());
        let center = radial * major_r + Vec3::new(0.0, y, 0.0);

        let mut ring_vks = Vec::with_capacity(ring_len);
        for &(dr, dy) in &ring_pts {
            let pos = center + radial * dr + Vec3::new(0.0, dy, 0.0);
            ring_vks.push(mesh.add_vertex(pos));
        }
        rings.push(ring_vks);
    }

    for s in 0..total_steps {
        let r0 = &rings[s];
        let r1 = &rings[s + 1];
        for i in 0..ring_len {
            let next = (i + 1) % ring_len;
            if params.left_handed {
                let _ = mesh.add_face(&[r0[i], r0[next], r1[next], r1[i]]);
            } else {
                let _ = mesh.add_face(&[r0[i], r1[i], r1[next], r0[next]]);
            }
        }
    }

    if let Some(first) = rings.first() {
        let mut rev = first.clone();
        if !params.left_handed {
            rev.reverse();
        }
        let _ = mesh.add_face(&rev);
    }
    if let Some(last) = rings.last() {
        let mut cap = last.clone();
        if params.left_handed {
            cap.reverse();
        }
        let _ = mesh.add_face(&cap);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

/// Standard structural steel / aluminum weldment cross-section profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructuralProfile {
    CircularPipe,
    SquareTube,
    RectTube,
    IBeam,
    LBeamAngle,
    CChannel,
}

/// Parameters for generating a structural beam or hollow pipe/tube solid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralBeamParams {
    pub profile: StructuralProfile,
    pub width: f32,
    pub height: f32,
    pub wall_thickness: f32,
    pub length: f32,
}

impl Default for StructuralBeamParams {
    fn default() -> Self {
        Self {
            profile: StructuralProfile::IBeam,
            width: 0.24,
            height: 0.36,
            wall_thickness: 0.03,
            length: 2.0,
        }
    }
}

/// Generates a watertight extruded structural beam or hollow pipe/tube along the +Y axis.
pub fn generate_structural_beam(params: &StructuralBeamParams) -> Mesh {
    let w = params.width.max(0.02);
    let h = params.height.max(0.02);
    let t = params.wall_thickness.clamp(0.002, (w.min(h)) * 0.42);
    let len = params.length.max(0.02);
    let half_l = len * 0.5;

    match params.profile {
        StructuralProfile::CircularPipe => {
            let r_out = w * 0.5;
            let r_in = (r_out - t).max(0.002);
            build_hollow_tube_rings(
                &regular_polygon_ring(r_out, 24),
                &regular_polygon_ring(r_in, 24),
                half_l,
            )
        }
        StructuralProfile::SquareTube | StructuralProfile::RectTube => {
            let hw = w * 0.5;
            let hh = if params.profile == StructuralProfile::SquareTube {
                hw
            } else {
                h * 0.5
            };
            let ihw = (hw - t).max(0.002);
            let ihh = (hh - t).max(0.002);
            let outer = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let inner = [(-ihw, -ihh), (ihw, -ihh), (ihw, ihh), (-ihw, ihh)];
            build_hollow_tube_rings(&outer, &inner, half_l)
        }
        StructuralProfile::IBeam => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let hwt = t * 0.5;
            let poly = [
                (-hw, -hh), (hw, -hh), (hw, -hh + t), (hwt, -hh + t),
                (hwt, hh - t), (hw, hh - t), (hw, hh), (-hw, hh),
                (-hw, hh - t), (-hwt, hh - t), (-hwt, -hh + t), (-hw, -hh + t),
            ];
            extrude_polygon_y(&poly, half_l)
        }
        StructuralProfile::LBeamAngle => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let poly = [
                (-hw, -hh), (hw, -hh), (hw, -hh + t),
                (-hw + t, -hh + t), (-hw + t, hh), (-hw, hh),
            ];
            extrude_polygon_y(&poly, half_l)
        }
        StructuralProfile::CChannel => {
            let hw = w * 0.5;
            let hh = h * 0.5;
            let poly = [
                (-hw, -hh), (hw, -hh), (hw, -hh + t), (-hw + t, -hh + t),
                (-hw + t, hh - t), (hw, hh - t), (hw, hh), (-hw, hh),
            ];
            extrude_polygon_y(&poly, half_l)
        }
    }
}

/// Parameters for generating a hollow curved pipe elbow / bend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipeElbowParams {
    pub outer_radius: f32,
    pub wall_thickness: f32,
    pub bend_radius: f32,
    pub bend_angle_deg: f32,
    pub arc_segments: usize,
    pub ring_segments: usize,
}

impl Default for PipeElbowParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.18,
            wall_thickness: 0.03,
            bend_radius: 0.60,
            bend_angle_deg: 90.0,
            arc_segments: 18,
            ring_segments: 20,
        }
    }
}

/// Generates a watertight hollow pipe elbow swept along a circular bend arc in the XY plane.
pub fn generate_pipe_elbow(params: &PipeElbowParams) -> Mesh {
    let r_out = params.outer_radius.max(0.02);
    let wall = params.wall_thickness.clamp(0.002, r_out * 0.45);
    let r_in = (r_out - wall).max(0.002);
    let r_bend = params.bend_radius.max(r_out * 1.2);
    let angle_rad = params.bend_angle_deg.clamp(10.0, 180.0).to_radians();
    let arc_segs = params.arc_segments.clamp(4, 64);
    let ring_segs = params.ring_segments.clamp(8, 48);

    let mut mesh = Mesh::new();
    let mut outer_rings = Vec::with_capacity(arc_segs + 1);
    let mut inner_rings = Vec::with_capacity(arc_segs + 1);

    for step in 0..=arc_segs {
        let theta = angle_rad * (step as f32 / arc_segs as f32);
        let dir_r = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let center = dir_r * r_bend;
        let mut o_ring = Vec::with_capacity(ring_segs);
        let mut i_ring = Vec::with_capacity(ring_segs);
        for j in 0..ring_segs {
            let phi = std::f32::consts::TAU * (j as f32 / ring_segs as f32);
            let offset_dir = dir_r * phi.cos() + Vec3::Z * phi.sin();
            o_ring.push(mesh.add_vertex(center + offset_dir * r_out));
            i_ring.push(mesh.add_vertex(center + offset_dir * r_in));
        }
        outer_rings.push(o_ring);
        inner_rings.push(i_ring);
    }

    for s in 0..arc_segs {
        for j in 0..ring_segs {
            let jn = (j + 1) % ring_segs;
            let _ = mesh.add_face(&[
                outer_rings[s][j], outer_rings[s][jn],
                outer_rings[s + 1][jn], outer_rings[s + 1][j],
            ]);
            let _ = mesh.add_face(&[
                inner_rings[s][j], inner_rings[s + 1][j],
                inner_rings[s + 1][jn], inner_rings[s][jn],
            ]);
        }
    }

    for j in 0..ring_segs {
        let jn = (j + 1) % ring_segs;
        let _ = mesh.add_face(&[
            outer_rings[0][j], inner_rings[0][j], inner_rings[0][jn], outer_rings[0][jn],
        ]);
        let last = arc_segs;
        let _ = mesh.add_face(&[
            outer_rings[last][j], outer_rings[last][jn], inner_rings[last][jn], inner_rings[last][j],
        ]);
    }

    mesh.update_face_weighted_normals(true);
    mesh
}

/// Parameters for generating a bolted circular pipe flange.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoltedFlangeParams {
    pub outer_radius: f32,
    pub bore_radius: f32,
    pub thickness: f32,
    pub bolt_circle_radius: f32,
    pub bolt_hole_radius: f32,
    pub bolt_count: usize,
}

impl Default for BoltedFlangeParams {
    fn default() -> Self {
        Self {
            outer_radius: 0.90,
            bore_radius: 0.32,
            thickness: 0.16,
            bolt_circle_radius: 0.68,
            bolt_hole_radius: 0.07,
            bolt_count: 6,
        }
    }
}

/// Generates a watertight bolted circular pipe flange with `bolt_count` pitch-circle bolt holes.
pub fn generate_bolted_flange_solid(params: &BoltedFlangeParams) -> Mesh {
    let r_out = params.outer_radius.max(0.1);
    let r_bore = params.bore_radius.clamp(0.02, r_out * 0.75);
    let half_t = (params.thickness * 0.5).max(0.01);
    let segs = 36usize;
    let mut flange = build_hollow_tube_rings(
        &regular_polygon_ring(r_out, segs),
        &regular_polygon_ring(r_bore, segs),
        half_t,
    );

    let n_bolts = params.bolt_count.clamp(0, 16);
    if n_bolts > 0 {
        let r_bc = params.bolt_circle_radius.clamp(r_bore + 0.05, r_out - 0.05);
        let r_hole = params.bolt_hole_radius.clamp(0.01, (r_out - r_bc) * 0.7);
        let cutter_base = build_solid_prism(
            &regular_polygon_ring(r_hole, 16),
            -half_t * 2.0,
            half_t * 2.0,
        );
        let mut cutters = Vec::with_capacity(n_bolts);
        for i in 0..n_bolts {
            let a = std::f32::consts::TAU * i as f32 / n_bolts as f32;
            let offset = Vec3::new(a.cos() * r_bc, 0.0, a.sin() * r_bc);
            let mut c = cutter_base.clone();
            for v in c.vertices.values_mut() {
                v.position += offset;
            }
            cutters.push(c);
        }
        let merged_cutters = merge_meshes(&cutters);
        if let Ok(cut) = flange.boolean(&merged_cutters, crate::boolean::BooleanOp::Difference) {
            flange = cut;
        }
    }
    flange.update_face_weighted_normals(true);
    flange
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piping_and_structural() {
        assert!(generate_helix_solid(&HelixParams::default()).face_count() > 50);
        for profile in [
            StructuralProfile::CircularPipe,
            StructuralProfile::SquareTube,
            StructuralProfile::RectTube,
            StructuralProfile::IBeam,
            StructuralProfile::LBeamAngle,
            StructuralProfile::CChannel,
        ] {
            let beam = generate_structural_beam(&StructuralBeamParams {
                profile,
                ..Default::default()
            });
            assert!(beam.face_count() >= 8);
        }
        assert!(generate_pipe_elbow(&PipeElbowParams::default()).face_count() > 100);
        assert!(generate_bolted_flange_solid(&BoltedFlangeParams::default()).face_count() > 100);
    }
}
