//! Mesh Generation & 3D BMesh Conversion for 2D CAD Sketches.
//!
//! Provides solid extrusion, revolve/lathe, and 3D Spline extraction from solved 2D sketches.

use super::entities::{Sketch, SketchEntity};
use crate::mesh::Mesh;
use crate::spline::{BezierPoint, Spline};
use core_math::Vec2;

/// Extrudes a closed 2D polygon profile from a sketch along the workplane normal into a 2-manifold BMesh.
#[must_use = "handle or propagate the result"]
pub fn extrude_sketch(sketch: &Sketch, depth: f32) -> Result<Mesh, String> {
    if !depth.is_finite() || depth.abs() <= 1e-6 {
        return Err("Extrude depth must be finite and non-zero".into());
    }
    let loops = extract_closed_polygon_loops(sketch);
    if loops.is_empty() {
        return Err("No closed polygon loops found in sketch to extrude".into());
    }

    let mut mesh = Mesh::new();
    let normal = sketch.workplane.normal;
    let offset_3d = normal * depth;

    for poly in loops {
        let n = poly.len();
        if n < 3 {
            continue;
        }

        let mut bottom_verts = Vec::with_capacity(n);
        let mut top_verts = Vec::with_capacity(n);

        // Create bottom and top vertices in 3D
        for &uv in &poly {
            let p_bottom = sketch.workplane.to_3d(uv);
            let p_top = p_bottom + offset_3d;
            bottom_verts.push(mesh.add_vertex(p_bottom));
            top_verts.push(mesh.add_vertex(p_top));
        }

        // Create quad side walls
        for i in 0..n {
            let next = (i + 1) % n;
            let v0 = bottom_verts[i];
            let v1 = bottom_verts[next];
            let v2 = top_verts[next];
            let v3 = top_verts[i];

            if depth >= 0.0 {
                mesh.add_face(&[v0, v1, v2, v3])
                    .map_err(|e| format!("Failed to create side wall: {:?}", e))?;
            } else {
                mesh.add_face(&[v3, v2, v1, v0])
                    .map_err(|e| format!("Failed to create side wall: {:?}", e))?;
            }
        }

        // Create bottom cap (reversed winding for outward normal)
        let mut bottom_reversed = bottom_verts.clone();
        bottom_reversed.reverse();
        if depth >= 0.0 {
            let _ = mesh.add_face(&bottom_reversed);
        } else {
            let _ = mesh.add_face(&bottom_verts);
        }

        // Create top cap
        if depth >= 0.0 {
            let _ = mesh.add_face(&top_verts);
        } else {
            let mut top_reversed = top_verts.clone();
            top_reversed.reverse();
            let _ = mesh.add_face(&top_reversed);
        }
    }

    let _ = mesh.recalculate_face_normals(false);
    Ok(mesh)
}

/// Revolves a 2D sketch profile around an axis on the workplane by `angle_rad`.
#[must_use = "handle or propagate the result"]
pub fn revolve_sketch(
    sketch: &Sketch,
    axis_origin: Vec2,
    axis_dir: Vec2,
    angle_rad: f32,
    segments: usize,
) -> Result<Mesh, String> {
    if !angle_rad.is_finite() || angle_rad.abs() <= 1e-6 {
        return Err("Revolve angle must be finite and non-zero".into());
    }
    let norm_axis = axis_dir.normalize_or_zero();
    if norm_axis == Vec2::ZERO || !norm_axis.is_finite() || !axis_origin.is_finite() {
        return Err("Revolve axis must be finite and non-zero".into());
    }
    let loops = extract_closed_polygon_loops(sketch);
    if loops.is_empty() {
        return Err("No closed polygon loops found in sketch to revolve".into());
    }

    let segs = segments.max(4);
    let mut mesh = Mesh::new();
    let perp_axis = Vec2::new(-norm_axis.y, norm_axis.x);
    let is_partial = angle_rad.abs() < std::f32::consts::TAU - 1e-3;

    for poly in loops {
        let n = poly.len();
        if n < 3 {
            continue;
        }

        let mut ring_vertices = Vec::with_capacity(segs + 1);

        for step in 0..=segs {
            let theta = (step as f32 / segs as f32) * angle_rad;
            let cos_t = theta.cos();
            let sin_t = theta.sin();

            let mut current_ring = Vec::with_capacity(n);
            for &p2d in &poly {
                let rel = p2d - axis_origin;
                let u_dist = rel.dot(norm_axis);
                let r_dist = rel.dot(perp_axis);

                let rotated_2d = axis_origin + norm_axis * u_dist + perp_axis * (r_dist * cos_t);
                let mut p3d = sketch.workplane.to_3d(rotated_2d);
                p3d += sketch.workplane.normal * (r_dist * sin_t);

                current_ring.push(mesh.add_vertex(p3d));
            }
            ring_vertices.push(current_ring);
        }

        // Bridge rings with quad faces
        for s in 0..segs {
            for i in 0..n {
                let next = (i + 1) % n;
                let v0 = ring_vertices[s][i];
                let v1 = ring_vertices[s][next];
                let v2 = ring_vertices[s + 1][next];
                let v3 = ring_vertices[s + 1][i];

                let _ = mesh.add_face(&[v0, v1, v2, v3]);
            }
        }

        if is_partial {
            let mut start_cap = ring_vertices[0].clone();
            start_cap.reverse();
            let _ = mesh.add_face(&start_cap);
            let _ = mesh.add_face(&ring_vertices[segs]);
        }
    }

    let _ = mesh.recalculate_face_normals(false);
    Ok(mesh)
}

/// Converts sketch entities into 3D cubic Bézier splines.
pub fn sketch_to_splines(sketch: &Sketch) -> Vec<Spline> {
    let mut splines = Vec::new();

    for entity in &sketch.entities {
        if entity.is_construction() {
            continue;
        }

        match entity {
            SketchEntity::Line(l) => {
                if let (Some(p1), Some(p2)) = (sketch.get_point(l.start), sketch.get_point(l.end)) {
                    let w1 = sketch.workplane.to_3d(p1.pos);
                    let w2 = sketch.workplane.to_3d(p2.pos);
                    let spline = Spline::with_points(
                        vec![BezierPoint::sharp(w1), BezierPoint::sharp(w2)],
                        false,
                    );
                    splines.push(spline);
                }
            }
            SketchEntity::Circle(c) => {
                if let Some(cp) = sketch.get_point(c.center) {
                    let center_3d = sketch.workplane.to_3d(cp.pos);
                    let circle_spline = Spline::circle(c.radius, center_3d);
                    splines.push(circle_spline);
                }
            }
            SketchEntity::Arc(a) => {
                if let (Some(cp), Some(sp), Some(ep)) = (
                    sketch.get_point(a.center),
                    sketch.get_point(a.start),
                    sketch.get_point(a.end),
                ) {
                    let c3 = sketch.workplane.to_3d(cp.pos);
                    let s3 = sketch.workplane.to_3d(sp.pos);
                    let e3 = sketch.workplane.to_3d(ep.pos);
                    let mid3 = (s3 + e3) * 0.5;
                    let spline = Spline::with_points(
                        vec![
                            BezierPoint::smooth(s3, (mid3 - s3) * 0.5),
                            BezierPoint::smooth(e3, (e3 - mid3) * 0.5),
                        ],
                        false,
                    );
                    let _ = c3;
                    splines.push(spline);
                }
            }
        }
    }

    splines
}

/// Helper to trace closed connected loops of sketch line/arc segments and circles.
fn extract_closed_polygon_loops(sketch: &Sketch) -> Vec<Vec<Vec2>> {
    let mut lines = Vec::new();
    let mut loops = Vec::new();
    for entity in &sketch.entities {
        match entity {
            SketchEntity::Line(l) if !l.is_construction => {
                if let (Some(p1), Some(p2)) = (sketch.get_point(l.start), sketch.get_point(l.end)) {
                    lines.push((p1.pos, p2.pos));
                }
            }
            SketchEntity::Arc(a) if !a.is_construction => {
                if let (Some(pc), Some(ps), Some(pe)) = (
                    sketch.get_point(a.center),
                    sketch.get_point(a.start),
                    sketch.get_point(a.end),
                ) {
                    let r = a.radius.max((ps.pos - pc.pos).length());
                    let a0 = (ps.pos.y - pc.pos.y).atan2(ps.pos.x - pc.pos.x);
                    let a1 = (pe.pos.y - pc.pos.y).atan2(pe.pos.x - pc.pos.x);
                    let mut sweep = if a.ccw { a1 - a0 } else { a0 - a1 };
                    if sweep <= 0.0 {
                        sweep += std::f32::consts::TAU;
                    }
                    let steps = 12usize;
                    let mut prev = ps.pos;
                    for s in 1..=steps {
                        let t = s as f32 / steps as f32;
                        let ang = if a.ccw { a0 + sweep * t } else { a0 - sweep * t };
                        let next = if s == steps {
                            pe.pos
                        } else {
                            pc.pos + Vec2::new(ang.cos() * r, ang.sin() * r)
                        };
                        lines.push((prev, next));
                        prev = next;
                    }
                }
            }
            SketchEntity::Circle(c) if !c.is_construction && c.radius > 1e-4 => {
                if let Some(pc) = sketch.get_point(c.center) {
                    let segs = 24usize;
                    let mut ring = Vec::with_capacity(segs);
                    for s in 0..segs {
                        let ang = (s as f32 / segs as f32) * std::f32::consts::TAU;
                        ring.push(pc.pos + Vec2::new(ang.cos() * c.radius, ang.sin() * c.radius));
                    }
                    loops.push(ring);
                }
            }
            _ => {}
        }
    }

    if lines.len() < 3 {
        return loops;
    }

    let mut visited = vec![false; lines.len()];

    for i in 0..lines.len() {
        if visited[i] {
            continue;
        }

        let mut current_loop = vec![lines[i].0, lines[i].1];
        visited[i] = true;
        let mut loop_closed = false;

        while !loop_closed {
            let Some(&last_pt) = current_loop.last() else {
                break;
            };
            let mut found_next = false;

            for j in 0..lines.len() {
                if visited[j] {
                    continue;
                }

                if (lines[j].0 - last_pt).length() < 1e-4 {
                    visited[j] = true;
                    if (lines[j].1 - current_loop[0]).length() < 1e-4 {
                        loop_closed = true;
                    } else {
                        current_loop.push(lines[j].1);
                    }
                    found_next = true;
                    break;
                } else if (lines[j].1 - last_pt).length() < 1e-4 {
                    visited[j] = true;
                    if (lines[j].0 - current_loop[0]).length() < 1e-4 {
                        loop_closed = true;
                    } else {
                        current_loop.push(lines[j].0);
                    }
                    found_next = true;
                    break;
                }
            }

            if !found_next {
                break;
            }
        }

        if loop_closed && current_loop.len() >= 3 {
            loops.push(current_loop);
        }
    }

    loops
}

fn resample_loop_2d(loop_pts: &[Vec2], target_count: usize) -> Vec<Vec2> {
    if loop_pts.len() < 2 || target_count <= loop_pts.len() {
        return loop_pts.to_vec();
    }
    let n = loop_pts.len();
    let mut cum_len = Vec::with_capacity(n + 1);
    cum_len.push(0.0_f32);
    let mut total = 0.0_f32;
    for i in 0..n {
        total += (loop_pts[(i + 1) % n] - loop_pts[i]).length();
        cum_len.push(total);
    }
    if total < 1e-6 {
        return loop_pts.to_vec();
    }
    let mut out = Vec::with_capacity(target_count);
    for k in 0..target_count {
        let d = (k as f32 / target_count as f32) * total;
        let mut seg = 0;
        while seg + 1 < n && cum_len[seg + 1] < d {
            seg += 1;
        }
        let s0 = cum_len[seg];
        let s1 = cum_len[seg + 1];
        let t = if (s1 - s0) > 1e-6 {
            ((d - s0) / (s1 - s0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        out.push(loop_pts[seg].lerp(loop_pts[(seg + 1) % n], t));
    }
    out
}

/// Sweeps closed 2D sketch profile(s) along a 3D polyline/spline path into a manifold solid.
#[must_use = "handle or propagate the result"]
pub fn sweep_sketch_along_points(
    sketch: &Sketch,
    path: &[core_math::Vec3],
) -> Result<Mesh, String> {
    let mut clean_path: Vec<core_math::Vec3> = Vec::with_capacity(path.len());
    for &pt in path {
        if pt.is_finite()
            && clean_path
                .last()
                .is_none_or(|prev| (pt - *prev).length_squared() > 1e-8)
        {
            clean_path.push(pt);
        }
    }
    if clean_path.len() < 2 {
        return Err("Sweep path must contain at least 2 distinct finite points".into());
    }
    let path = &clean_path;
    let loops = extract_closed_polygon_loops(sketch);
    if loops.is_empty() {
        return Err("No closed polygon loops found in sketch to sweep".into());
    }

    let mut mesh = Mesh::new();
    let mut tangents: Vec<core_math::Vec3> = Vec::with_capacity(path.len());
    for i in 0..path.len() {
        let t = if i == 0 {
            path[1] - path[0]
        } else if i + 1 == path.len() {
            path[i] - path[i - 1]
        } else {
            path[i + 1] - path[i - 1]
        };
        tangents.push(t.normalize_or_zero());
    }

    for poly in loops {
        let m = poly.len();
        if m < 3 {
            continue;
        }
        let mut rings = Vec::with_capacity(path.len());
        let mut prev_t = tangents[0];
        let mut u_axis = if prev_t.y.abs() < 0.9 {
            prev_t.cross(core_math::Vec3::Y).normalize_or_zero()
        } else {
            prev_t.cross(core_math::Vec3::X).normalize_or_zero()
        };
        let mut v_axis = prev_t.cross(u_axis).normalize_or_zero();

        for (step, &center) in path.iter().enumerate() {
            let t = tangents[step];
            if step > 0 {
                let prev_u = u_axis;
                let q = core_math::Quat::from_rotation_arc(prev_t, t);
                let cand_u = q * u_axis;
                u_axis = if cand_u.is_finite() && cand_u.length_squared() > 1e-6 {
                    cand_u.normalize()
                } else {
                    prev_u
                };
                let cand_v = t.cross(u_axis);
                if cand_v.is_finite() && cand_v.length_squared() > 1e-6 {
                    v_axis = cand_v.normalize();
                    u_axis = v_axis.cross(t).normalize_or_zero();
                }
                prev_t = t;
            }
            let mut ring = Vec::with_capacity(m);
            for &uv in &poly {
                let p3 = center + u_axis * uv.x + v_axis * uv.y;
                ring.push(mesh.add_vertex(p3));
            }
            rings.push(ring);
        }

        for r in 0..rings.len() - 1 {
            for i in 0..m {
                let next = (i + 1) % m;
                let _ = mesh.add_face(&[
                    rings[r][i],
                    rings[r][next],
                    rings[r + 1][next],
                    rings[r + 1][i],
                ]);
            }
        }
        let mut cap0 = rings[0].clone();
        cap0.reverse();
        let _ = mesh.add_face(&cap0);
        let _ = mesh.add_face(&rings[rings.len() - 1]);
    }

    let _ = mesh.recalculate_face_normals(false);
    Ok(mesh)
}

fn signed_area_2d(pts: &[Vec2]) -> f32 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area2 = 0.0_f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area2 += a.x * b.y - b.x * a.y;
    }
    area2 * 0.5
}

/// Lofts a manifold solid between two closed 2D sketch profiles on their respective workplanes.
#[must_use = "handle or propagate the result"]
pub fn loft_sketches(sketch_a: &Sketch, sketch_b: &Sketch) -> Result<Mesh, String> {
    let loops_a = extract_closed_polygon_loops(sketch_a);
    let loops_b = extract_closed_polygon_loops(sketch_b);
    let (Some(la), Some(lb)) = (loops_a.first(), loops_b.first()) else {
        return Err("Both sketches must contain closed polygon loops to loft".into());
    };
    let count = la.len().max(lb.len()).max(8);
    let pa = resample_loop_2d(la, count);
    let mut pb = resample_loop_2d(lb, count);
    if signed_area_2d(&pa) * signed_area_2d(&pb) < 0.0 {
        pb.reverse();
    }

    let mut mesh = Mesh::new();
    let ring_a: Vec<_> = pa
        .iter()
        .map(|&uv| mesh.add_vertex(sketch_a.workplane.to_3d(uv)))
        .collect();
    let ring_b: Vec<_> = pb
        .iter()
        .map(|&uv| mesh.add_vertex(sketch_b.workplane.to_3d(uv)))
        .collect();

    for i in 0..count {
        let next = (i + 1) % count;
        let _ = mesh.add_face(&[ring_a[i], ring_a[next], ring_b[next], ring_b[i]]);
    }
    let mut cap_a = ring_a;
    cap_a.reverse();
    let _ = mesh.add_face(&cap_a);
    let _ = mesh.add_face(&ring_b);
    let _ = mesh.recalculate_face_normals(false);
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch::workplane::Workplane;
    use core_math::{vec2, vec3};

    #[test]
    fn test_extrude_sketch_rectangle() {
        let mut sketch = Sketch::new("BoxSketch", Workplane::xy());
        sketch.add_rectangle(vec2(0.0, 0.0), vec2(20.0, 10.0));

        let mesh = extrude_sketch(&sketch, 15.0).expect("Extrusion must succeed");
        assert_eq!(mesh.vertex_count(), 8);
        assert_eq!(mesh.face_count(), 6);
        assert_eq!(mesh.euler_characteristic(), 2);
    }

    #[test]
    fn test_sweep_and_loft_sketches() {
        let mut sa = Sketch::new("LoftA", Workplane::xy());
        sa.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
        let mut sb = Sketch::new(
            "LoftB",
            Workplane::from_point_and_normal(vec3(0.0, 0.0, 4.0), vec3(0.0, 0.0, 1.0)),
        );
        sb.add_rectangle(vec2(-0.5, -0.5), vec2(0.5, 0.5));

        let lofted = loft_sketches(&sa, &sb).expect("Loft succeeds");
        assert!(lofted.face_count() >= 10);

        let path = vec![
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 2.0, 0.0),
            vec3(1.5, 4.0, 0.0),
        ];
        let swept = sweep_sketch_along_points(&sa, &path).expect("Sweep succeeds");
        assert!(swept.face_count() >= 10);

        let mut sc = Sketch::new("CircleSketch", Workplane::xy());
        let c = sc.add_point(Vec2::ZERO);
        sc.entities.push(SketchEntity::Circle(crate::sketch::entities::SketchCircle {
            center: c,
            radius: 1.5,
            is_construction: false,
        }));
        let cyl = extrude_sketch(&sc, 2.0).expect("Circle extrusion succeeds");
        assert!(cyl.face_count() >= 26);
    }

    #[test]
    fn test_sketch_mesh_gen_hardening_and_partial_revolve_caps() {
        let mut sk = Sketch::new("Rect", Workplane::xy());
        sk.add_rectangle(vec2(1.0, 0.0), vec2(2.0, 1.0));

        assert!(extrude_sketch(&sk, 0.0).is_err());
        assert!(extrude_sketch(&sk, f32::NAN).is_err());
        assert!(revolve_sketch(&sk, Vec2::ZERO, Vec2::ZERO, 1.0, 8).is_err());
        assert!(revolve_sketch(&sk, Vec2::ZERO, Vec2::Y, 0.0, 8).is_err());

        // Partial 90-degree revolve should include 2 end-cap faces (8*4 + 2 = 34 faces)
        let partial = revolve_sketch(&sk, Vec2::ZERO, Vec2::Y, std::f32::consts::FRAC_PI_2, 8)
            .expect("Partial revolve succeeds");
        assert_eq!(partial.face_count(), 34);

        // Opposite-winding loft should align loop winding without twisting
        let mut s_ccw = Sketch::new("CCW", Workplane::xy());
        s_ccw.add_rectangle(vec2(-1.0, -1.0), vec2(1.0, 1.0));
        let mut s_cw = Sketch::new(
            "CW",
            Workplane::from_point_and_normal(vec3(0.0, 0.0, 2.0), vec3(0.0, 0.0, 1.0)),
        );
        let q0 = s_cw.add_point(vec2(-0.5, -0.5));
        let q1 = s_cw.add_point(vec2(-0.5, 0.5));
        let q2 = s_cw.add_point(vec2(0.5, 0.5));
        let q3 = s_cw.add_point(vec2(0.5, -0.5));
        s_cw.add_line(q0, q1);
        s_cw.add_line(q1, q2);
        s_cw.add_line(q2, q3);
        s_cw.add_line(q3, q0);
        let untwisted = loft_sketches(&s_ccw, &s_cw).expect("Opposite-winding loft succeeds");
        assert_eq!(untwisted.face_count(), 10);
    }
}
