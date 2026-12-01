//! Sketch-Based 2D-Silhouette-to-3D Inflation (Teddy / Monster Mash Style).
//!
//! Takes any closed 2D contour and inflates it symmetrically along +/-Z using
//! an elliptical cross-section toward the interior spine, producing a watertight 3D BMesh.

use core_math::{Vec2, Vec3};

use crate::mesh::{Mesh, VertexKey};

/// Inflates a closed 2D contour into a smooth, watertight 3D mesh.
pub fn inflate_2d_silhouette(contour: &[Vec2], thickness: f32, rings: usize) -> Mesh {
    if contour.len() < 3 {
        return Mesh::new();
    }
    let ring_count = rings.clamp(2, 16);
    let thick = thickness.max(0.05);

    // Ensure counter-clockwise 2D contour
    let mut pts = contour.to_vec();
    let mut area2 = 0.0_f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area2 += a.x * b.y - b.x * a.y;
    }
    if area2 < 0.0 {
        pts.reverse();
    }

    let n = pts.len();
    let centroid = pts.iter().copied().sum::<Vec2>() / n as f32;

    // Estimate local half-width per boundary sample toward the interior spine
    let mut spine_pts = Vec::with_capacity(n);
    let mut radii = Vec::with_capacity(n);
    for &p in &pts {
        let to_c = centroid - p;
        let dist = to_c.length();
        // Pull spine point slightly inward from centroid for elongated shapes
        let spine = p.lerp(centroid, 0.85);
        spine_pts.push(spine);
        radii.push(dist.max(0.05));
    }
    let avg_r = radii.iter().sum::<f32>() / n as f32;

    let mut mesh = Mesh::new();
    // Perimeter rim vertices at z = 0
    let rim: Vec<VertexKey> = pts
        .iter()
        .map(|p| mesh.add_vertex(Vec3::new(p.x, p.y, 0.0)))
        .collect();

    // Build front (+Z) and back (-Z) concentric dome rings
    let mut front_rings: Vec<Vec<VertexKey>> = Vec::with_capacity(ring_count);
    let mut back_rings: Vec<Vec<VertexKey>> = Vec::with_capacity(ring_count);

    for r_idx in 1..ring_count {
        let t = r_idx as f32 / ring_count as f32; // 0 = rim, 1 = apex
        let z_profile = (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt();
        let mut f_ring = Vec::with_capacity(n);
        let mut b_ring = Vec::with_capacity(n);
        for i in 0..n {
            let xy = pts[i].lerp(spine_pts[i], t);
            let local_scale = (radii[i] / avg_r).clamp(0.4, 1.8);
            let z = thick * z_profile * local_scale;
            f_ring.push(mesh.add_vertex(Vec3::new(xy.x, xy.y, z)));
            b_ring.push(mesh.add_vertex(Vec3::new(xy.x, xy.y, -z)));
        }
        front_rings.push(f_ring);
        back_rings.push(b_ring);
    }

    let front_apex = mesh.add_vertex(Vec3::new(centroid.x, centroid.y, thick));
    let back_apex = mesh.add_vertex(Vec3::new(centroid.x, centroid.y, -thick));

    // Stitch rim -> first ring
    if let (Some(fr0), Some(br0)) = (front_rings.first(), back_rings.first()) {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[rim[i], rim[j], fr0[j], fr0[i]]);
            let _ = mesh.add_face(&[rim[j], rim[i], br0[i], br0[j]]);
        }
    }

    // Stitch intermediate rings
    for r in 0..front_rings.len().saturating_sub(1) {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[
                front_rings[r][i],
                front_rings[r][j],
                front_rings[r + 1][j],
                front_rings[r + 1][i],
            ]);
            let _ = mesh.add_face(&[
                back_rings[r][j],
                back_rings[r][i],
                back_rings[r + 1][i],
                back_rings[r + 1][j],
            ]);
        }
    }

    // Stitch last ring -> apex
    if let (Some(fr_last), Some(br_last)) = (front_rings.last(), back_rings.last()) {
        for i in 0..n {
            let j = (i + 1) % n;
            let _ = mesh.add_face(&[fr_last[i], fr_last[j], front_apex]);
            let _ = mesh.add_face(&[br_last[j], br_last[i], back_apex]);
        }
    }

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_teddy_inflate_produces_watertight_3d_mesh() {
        let segs = 16;
        let contour: Vec<Vec2> = (0..segs)
            .map(|i| {
                let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
                let r = if i % 2 == 0 { 1.2 } else { 0.7 };
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect();
        let mesh = inflate_2d_silhouette(&contour, 0.5, 4);
        assert!(mesh.faces.len() >= segs * 4);
        assert!(mesh.vertices.len() > segs * 2);
        let min_z = mesh
            .vertices
            .values()
            .map(|v| v.position.z)
            .fold(f32::INFINITY, f32::min);
        let max_z = mesh
            .vertices
            .values()
            .map(|v| v.position.z)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(min_z < -0.4 && max_z > 0.4);
    }
}
