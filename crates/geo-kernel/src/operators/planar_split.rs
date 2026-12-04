//! SketchUp-Style Planar Face Auto-Splitting & Inference.
//!
//! Splits a planar polygon face by an arbitrary closed 2D/3D loop (rectangle,
//! circle, or custom drawn contour), creating an independent inner face and
//! clean surrounding bridge quads/triangles ready for immediate Push-Pull.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, MeshError, VertexKey};

/// Splits `face` using a closed `loop_3d` projected onto the face's plane.
/// Returns `(inner_face, surrounding_ring_faces)`.
#[must_use = "handle or propagate the result"]
pub fn split_face_with_planar_loop(
    mesh: &mut Mesh,
    face: FaceKey,
    loop_3d: &[Vec3],
) -> Result<(FaceKey, Vec<FaceKey>), MeshError> {
    if loop_3d.len() < 3 {
        return Err(MeshError::InvalidFace(face));
    }
    let outer_verts = mesh.face_vertices(face);
    if outer_verts.len() < 3 {
        return Err(MeshError::InvalidFace(face));
    }
    let normal = mesh.compute_face_normal_newell(&outer_verts);
    let centroid = mesh.face_centroid(face);

    // Project loop onto face plane
    let mut pts: Vec<Vec3> = loop_3d
        .iter()
        .map(|&p| p - normal * normal.dot(p - centroid))
        .collect();

    // Ensure inner loop winding matches the outer face normal
    let mut loop_n = Vec3::ZERO;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        loop_n += (a - pts[0]).cross(b - pts[0]);
    }
    if loop_n.dot(normal) < 0.0 {
        pts.reverse();
    }

    mesh.delete_face(face);

    let inner_verts: Vec<VertexKey> = pts.iter().map(|&p| mesh.add_vertex(p)).collect();
    let inner_face = mesh.add_face(&inner_verts)?;

    // Build radial bridge faces between outer boundary and inner loop.
    // Match each outer vertex to its closest inner vertex by index/angle.
    let m = outer_verts.len();
    let k = inner_verts.len();
    let mut ring_faces = Vec::new();

    // Find inner index closest to outer_verts[0]
    let p0 = mesh.vertices[outer_verts[0]].position;
    let mut offset = 0usize;
    let mut best_d = f32::INFINITY;
    for (j, &iv) in inner_verts.iter().enumerate() {
        let d = (mesh.vertices[iv].position - p0).length_squared();
        if d < best_d {
            best_d = d;
            offset = j;
        }
    }

    // Walk outer edges and inner edges proportionally so all segments are covered cleanly
    let mut i_curr = 0usize;
    for o_idx in 0..m {
        let o0 = outer_verts[o_idx];
        let o1 = outer_verts[(o_idx + 1) % m];
        let target_i = ((o_idx + 1) * k) / m;

        let i_start = inner_verts[(offset + i_curr) % k];
        let i_end = inner_verts[(offset + target_i) % k];

        if i_start == i_end {
            if let Ok(fk) = mesh.add_face(&[o0, o1, i_start]) {
                ring_faces.push(fk);
            }
        } else {
            let mut strip = vec![o0, o1];
            let mut step = target_i;
            loop {
                strip.push(inner_verts[(offset + step) % k]);
                if step == i_curr {
                    break;
                }
                step -= 1;
            }
            if let Ok(fk) = mesh.add_face(&strip) {
                ring_faces.push(fk);
            }
        }
        i_curr = target_i;
    }

    Ok((inner_face, ring_faces))
}

/// Splits `face` with an axis-aligned rectangle in the face's local frame.
#[must_use = "handle or propagate the result"]
pub fn split_face_with_rect(
    mesh: &mut Mesh,
    face: FaceKey,
    width_ratio: f32,
    height_ratio: f32,
) -> Result<(FaceKey, Vec<FaceKey>), MeshError> {
    let outer = mesh.face_vertices(face);
    if outer.len() < 3 {
        return Err(MeshError::InvalidFace(face));
    }
    let centroid = mesh.face_centroid(face);
    let normal = mesh.compute_face_normal_newell(&outer);
    let edge_dir = (mesh.vertices[outer[1]].position - mesh.vertices[outer[0]].position)
        .normalize_or_zero();
    let u_axis = (edge_dir - normal * normal.dot(edge_dir)).normalize_or_zero();
    let v_axis = normal.cross(u_axis).normalize_or_zero();

    let mut max_u = 0.0_f32;
    let mut max_v = 0.0_f32;
    for &vk in &outer {
        let rel = mesh.vertices[vk].position - centroid;
        max_u = max_u.max(rel.dot(u_axis).abs());
        max_v = max_v.max(rel.dot(v_axis).abs());
    }
    let hu = (max_u * width_ratio.clamp(0.1, 0.9)).max(0.02);
    let hv = (max_v * height_ratio.clamp(0.1, 0.9)).max(0.02);
    let loop_3d = vec![
        centroid - u_axis * hu - v_axis * hv,
        centroid + u_axis * hu - v_axis * hv,
        centroid + u_axis * hu + v_axis * hv,
        centroid - u_axis * hu + v_axis * hv,
    ];
    split_face_with_planar_loop(mesh, face, &loop_3d)
}

/// Splits `face` with an N-gon circle in the face's local frame.
#[must_use = "handle or propagate the result"]
pub fn split_face_with_circle(
    mesh: &mut Mesh,
    face: FaceKey,
    radius_ratio: f32,
    segments: usize,
) -> Result<(FaceKey, Vec<FaceKey>), MeshError> {
    let outer = mesh.face_vertices(face);
    if outer.len() < 3 {
        return Err(MeshError::InvalidFace(face));
    }
    let centroid = mesh.face_centroid(face);
    let normal = mesh.compute_face_normal_newell(&outer);
    let edge_dir = (mesh.vertices[outer[1]].position - mesh.vertices[outer[0]].position)
        .normalize_or_zero();
    let u_axis = (edge_dir - normal * normal.dot(edge_dir)).normalize_or_zero();
    let v_axis = normal.cross(u_axis).normalize_or_zero();

    let min_ext = outer
        .iter()
        .map(|&vk| (mesh.vertices[vk].position - centroid).length())
        .fold(f32::INFINITY, f32::min);
    let r = (min_ext * radius_ratio.clamp(0.1, 0.85)).max(0.02);
    let segs = segments.max(6);
    let mut loop_3d = Vec::with_capacity(segs);
    for i in 0..segs {
        let ang = (i as f32 / segs as f32) * std::f32::consts::TAU;
        loop_3d.push(centroid + u_axis * (r * ang.cos()) + v_axis * (r * ang.sin()));
    }
    split_face_with_planar_loop(mesh, face, &loop_3d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_planar_split_rect_and_circle_preserve_normals() {
        let mut mesh = Primitives::create_cube(2.0);
        let top = mesh
            .faces
            .keys()
            .find(|&fk| {
                let vs = mesh.face_vertices(fk);
                mesh.compute_face_normal_newell(&vs).y > 0.9
            })
            .unwrap();
        let (inner, ring) = split_face_with_rect(&mut mesh, top, 0.5, 0.5).unwrap();
        let inner_vs = mesh.face_vertices(inner);
        assert!(mesh.compute_face_normal_newell(&inner_vs).y > 0.9);
        assert_eq!(ring.len(), 4);
        assert_eq!(mesh.faces.len(), 6 - 1 + 1 + 4);

        let front = mesh
            .faces
            .keys()
            .find(|&fk| {
                let vs = mesh.face_vertices(fk);
                mesh.compute_face_normal_newell(&vs).z > 0.9
            })
            .unwrap();
        let (c_inner, c_ring) = split_face_with_circle(&mut mesh, front, 0.4, 8).unwrap();
        let c_vs = mesh.face_vertices(c_inner);
        assert!(mesh.compute_face_normal_newell(&c_vs).z > 0.9);
        assert_eq!(c_ring.len(), 4);
    }
}
