//! 3D Solid Patterns, Mirror, Auto Chamfer/Fillet & Drafted Sketch Extrusion.

use crate::loose_parts::merge_meshes;
use crate::mesh::{EdgeKey, FaceKey, Mesh, MeshError};
use crate::sketch::Sketch;
use core_math::{Quat, Vec3};

/// Generates a 1D or 2D linear array of `mesh` along `dir_x` and `dir_y`.
pub fn linear_pattern_mesh(
    mesh: &Mesh,
    dir_x: Vec3,
    spacing_x: f32,
    count_x: usize,
    dir_y: Vec3,
    spacing_y: f32,
    count_y: usize,
) -> Mesh {
    let cx = count_x.clamp(1, 64);
    let cy = count_y.clamp(1, 64);
    let dx = if dir_x.length_squared() > 1e-8 {
        dir_x.normalize()
    } else {
        Vec3::X
    };
    let dy = if dir_y.length_squared() > 1e-8 {
        dir_y.normalize()
    } else {
        Vec3::Y
    };

    let mut instances = Vec::with_capacity(cx * cy);
    for iy in 0..cy {
        for ix in 0..cx {
            let offset = dx * (spacing_x * ix as f32) + dy * (spacing_y * iy as f32);
            let mut inst = mesh.clone();
            if offset.length_squared() > 0.0 {
                for v in inst.vertices.values_mut() {
                    v.position += offset;
                }
            }
            instances.push(inst);
        }
    }
    let mut out = merge_meshes(&instances);
    out.update_face_weighted_normals(true);
    out
}

/// Generates a circular/polar array of `mesh` around `axis` passing through `origin`.
pub fn circular_pattern_mesh(
    mesh: &Mesh,
    origin: Vec3,
    axis: Vec3,
    count: usize,
    total_angle_deg: f32,
    rotate_instances: bool,
) -> Mesh {
    let n = count.clamp(1, 128);
    let ax = if axis.length_squared() > 1e-8 {
        axis.normalize()
    } else {
        Vec3::Y
    };
    let full_circle = (total_angle_deg - 360.0).abs() < 1e-3;
    let step_rad = if n <= 1 {
        0.0
    } else if full_circle {
        total_angle_deg.to_radians() / n as f32
    } else {
        total_angle_deg.to_radians() / (n - 1) as f32
    };

    let mut instances = Vec::with_capacity(n);
    for i in 0..n {
        let angle = step_rad * i as f32;
        let rot = Quat::from_axis_angle(ax, angle);
        let mut inst = mesh.clone();
        if angle.abs() > 1e-6 {
            if rotate_instances {
                for v in inst.vertices.values_mut() {
                    v.position = origin + rot * (v.position - origin);
                }
            } else {
                let (bmin, bmax) = mesh.bounding_box();
                let center = (bmin + bmax) * 0.5;
                let new_center = origin + rot * (center - origin);
                let delta = new_center - center;
                for v in inst.vertices.values_mut() {
                    v.position += delta;
                }
            }
        }
        instances.push(inst);
    }
    let mut out = merge_meshes(&instances);
    out.update_face_weighted_normals(true);
    out
}

/// Mirrors `mesh` across the plane defined by `plane_point` and `plane_normal`,
/// reversing face winding so surface normals remain outward-pointing.
pub fn mirror_mesh_plane(mesh: &Mesh, plane_point: Vec3, plane_normal: Vec3) -> Mesh {
    let n = if plane_normal.length_squared() > 1e-8 {
        plane_normal.normalize()
    } else {
        Vec3::X
    };

    let mut mirrored = mesh.clone();
    for v in mirrored.vertices.values_mut() {
        let d = (v.position - plane_point).dot(n);
        v.position -= n * (2.0 * d);
    }

    let all_faces: Vec<FaceKey> = mirrored.faces.keys().collect();
    let _ = mirrored.flip_face_normals(&all_faces);
    mirrored.update_face_weighted_normals(true);
    mirrored
}

/// Automatically detects sharp CAD edges (dihedral angle >= `min_dihedral_deg`)
/// and applies a mitered chamfer (`segments = 1`) or rounded fillet (`segments >= 2`).
#[must_use = "handle or propagate the result"]
pub fn chamfer_or_fillet_sharp_edges(
    mesh: &Mesh,
    min_dihedral_deg: f32,
    width: f32,
    segments: usize,
) -> Result<Mesh, MeshError> {
    let cos_thresh = min_dihedral_deg.clamp(5.0, 175.0).to_radians().cos();
    let mut sharp_edges: Vec<EdgeKey> = Vec::new();
    for ek in mesh.edges.keys() {
        let faces = mesh.edge_faces(ek);
        if faces.len() == 2 {
            let n0 = mesh.faces[faces[0]].normal;
            let n1 = mesh.faces[faces[1]].normal;
            if n0.is_finite() && n1.is_finite() && n0.dot(n1) <= cos_thresh {
                sharp_edges.push(ek);
            }
        }
    }
    let mut out = mesh.clone();
    if !sharp_edges.is_empty() && width > 1e-5 {
        out.bevel_edges_miter(&sharp_edges, width, segments.max(1))?;
        out.update_face_weighted_normals(true);
    }
    Ok(out)
}

/// Extrudes a 2D `Sketch` along its workplane normal by `depth` and applies a
/// casting/molding draft angle (`draft_angle_deg`: positive tapers inward, negative flares outward).
#[must_use = "handle or propagate the result"]
pub fn extrude_sketch_with_draft(
    sketch: &Sketch,
    depth: f32,
    draft_angle_deg: f32,
) -> Result<Mesh, String> {
    let mut mesh = crate::extrude_sketch(sketch, depth)?;
    if draft_angle_deg.abs() < 1e-3 {
        return Ok(mesh);
    }

    let n = sketch.workplane.normal.normalize_or_zero();
    if n == Vec3::ZERO {
        return Ok(mesh);
    }
    let orig = sketch.workplane.origin;
    let half_d = depth * 0.5;
    let mut top_vks = Vec::new();
    let mut top_centroid = Vec3::ZERO;
    for (vk, v) in &mesh.vertices {
        let proj = (v.position - orig).dot(n);
        if (depth >= 0.0 && proj > half_d) || (depth < 0.0 && proj < half_d) {
            top_vks.push(vk);
            top_centroid += v.position;
        }
    }
    if !top_vks.is_empty() {
        top_centroid /= top_vks.len() as f32;
        let mut avg_r = 0.0f32;
        for &vk in &top_vks {
            let radial = mesh.vertices[vk].position - top_centroid;
            let planar = radial - n * radial.dot(n);
            avg_r += planar.length();
        }
        avg_r = (avg_r / top_vks.len() as f32).max(1e-4);
        let inset = depth.abs() * draft_angle_deg.clamp(-45.0, 45.0).to_radians().tan();
        let scale = ((avg_r - inset) / avg_r).clamp(0.05, 4.0);
        for vk in top_vks {
            let p = mesh.vertices[vk].position;
            let rel = p - top_centroid;
            let axial = n * rel.dot(n);
            let planar = rel - axial;
            mesh.vertices[vk].position = top_centroid + axial + planar * scale;
        }
        mesh.update_face_weighted_normals(true);
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::Workplane;

    #[test]
    fn test_patterns_mirror_chamfer_and_draft_extrude() {
        let cube = Primitives::create_cube(0.5);
        let lin = linear_pattern_mesh(&cube, Vec3::X, 1.0, 3, Vec3::Z, 1.0, 2);
        assert_eq!(lin.face_count(), cube.face_count() * 6);

        let circ = circular_pattern_mesh(&cube, Vec3::ZERO, Vec3::Y, 6, 360.0, true);
        assert_eq!(circ.face_count(), cube.face_count() * 6);

        let mirrored = mirror_mesh_plane(&cube, Vec3::new(2.0, 0.0, 0.0), Vec3::X);
        assert_eq!(mirrored.face_count(), cube.face_count());

        let chamfered = chamfer_or_fillet_sharp_edges(&cube, 45.0, 0.05, 1).expect("chamfer");
        assert!(chamfered.face_count() > cube.face_count());

        let mut sk = Sketch::new("Square", Workplane::xy());
        sk.add_rectangle(core_math::vec2(-1.0, -1.0), core_math::vec2(1.0, 1.0));
        let drafted = extrude_sketch_with_draft(&sk, 1.0, 15.0).expect("drafted extrude");
        assert!(drafted.face_count() >= 6);
    }
}
