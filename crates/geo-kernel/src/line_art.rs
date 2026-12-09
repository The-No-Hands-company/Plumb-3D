//! Freestyle / Line Art Contour & Crease Edge Extraction.

use crate::mesh::Mesh;
use core_math::Vec3;

/// Extracts view-dependent silhouette, boundary, and crease edges for Line Art rendering.
#[must_use]
pub fn extract_line_art_contours(
    mesh: &Mesh,
    view_dir: Vec3,
    crease_angle_rad: f32,
) -> Vec<(Vec3, Vec3)> {
    let view_n = view_dir.normalize_or_zero();
    let cos_thresh = crease_angle_rad.clamp(0.0, std::f32::consts::PI).cos();
    let mut lines = Vec::new();

    for edge in mesh.edges.values() {
        let he = &mesh.half_edges[edge.half_edge];
        let twin = &mesh.half_edges[he.twin];
        let p0 = mesh.vertices[he.origin].position;
        let p1 = mesh.vertices[he.target].position;

        let include = match (he.face, twin.face) {
            (Some(fa), Some(fb)) => {
                let na = mesh.faces[fa].normal;
                let nb = mesh.faces[fb].normal;
                let front_a = na.dot(view_n) < 0.0;
                let front_b = nb.dot(view_n) < 0.0;
                let is_silhouette = front_a != front_b;
                let is_crease = edge.is_sharp || edge.crease_weight > 0.0 || na.dot(nb) < cos_thresh;
                is_silhouette || is_crease
            }
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        };

        if include {
            lines.push((p0, p1));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_extract_line_art_contours_when_cube_should_extract_all_12_sharp_edges() {
        let mut cube = Primitives::create_cube(2.0);
        cube.update_normals();
        let lines = extract_line_art_contours(&cube, Vec3::new(0.5, 0.5, 1.0), 0.5);
        assert_eq!(lines.len(), 12);
    }
}
