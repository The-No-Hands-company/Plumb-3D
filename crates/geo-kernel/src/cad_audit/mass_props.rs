//! CAD Mass Properties & Physical Inertia Tensor
//!
//! Evaluates exact volume, surface area, center of mass, total mass,
//! second-order inertia tensor matrix, principal moments, and radii of gyration
//! using polyhedral divergence integration (Mirtich-Eberly formulation).

use core_math::Vec3;
use serde::{Deserialize, Serialize};

use super::config::MaterialDensity;
use crate::mesh::Mesh;

/// Physical Mass Properties and Inertia Tensor of a solid body
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadMassProperties {
    /// Total external surface area in m^2
    pub surface_area_m2: f32,
    /// Total enclosed volume in m^3
    pub volume_m3: f32,
    /// Material density in kg/m^3
    pub density_kg_m3: f32,
    /// Total mass in kilograms (kg)
    pub mass_kg: f32,
    /// Center of mass / centroid [Cx, Cy, Cz] in local meters
    pub center_of_mass: Vec3,
    /// 3x3 Inertia tensor relative to local origin [Ixx, Iyy, Izz, Ixy, Ixz, Iyz] in kg*m^2
    pub inertia_origin: [f32; 6],
    /// 3x3 Inertia tensor relative to Center of Mass [Ixx, Iyy, Izz, Ixy, Ixz, Iyz] in kg*m^2
    pub inertia_centroid: [f32; 6],
    /// Principal moments of inertia (I1 <= I2 <= I3) in kg*m^2
    pub principal_moments: Vec3,
    /// Radii of gyration (kx, ky, kz) in meters
    pub radius_of_gyration: Vec3,
    /// Axis-aligned bounding box minimum corner
    pub aabb_min: Vec3,
    /// Axis-aligned bounding box maximum corner
    pub aabb_max: Vec3,
}

/// Calculate exact polyhedral mass properties for a mesh
pub fn compute_mass_properties(mesh: &Mesh, material: MaterialDensity) -> CadMassProperties {
    let density = material.density_kg_m3();

    let mut total_area = 0.0f32;
    let mut total_vol = 0.0f32;
    let mut com_accum = Vec3::ZERO;

    let mut int_x2 = 0.0f32;
    let mut int_y2 = 0.0f32;
    let mut int_z2 = 0.0f32;
    let mut int_xy = 0.0f32;
    let mut int_xz = 0.0f32;
    let mut int_yz = 0.0f32;

    let mut aabb_min = Vec3::splat(f32::INFINITY);
    let mut aabb_max = Vec3::splat(f32::NEG_INFINITY);

    for v in mesh.vertices.values() {
        aabb_min = aabb_min.min(v.position);
        aabb_max = aabb_max.max(v.position);
    }

    if mesh.vertices.is_empty() || mesh.faces.is_empty() {
        return CadMassProperties {
            surface_area_m2: 0.0,
            volume_m3: 0.0,
            density_kg_m3: density,
            mass_kg: 0.0,
            center_of_mass: Vec3::ZERO,
            inertia_origin: [0.0; 6],
            inertia_centroid: [0.0; 6],
            principal_moments: Vec3::ZERO,
            radius_of_gyration: Vec3::ZERO,
            aabb_min: Vec3::ZERO,
            aabb_max: Vec3::ZERO,
        };
    }

    // Iterate through all polygon faces triangulated
    for face in mesh.faces.values() {
        let pts = get_face_vertices(mesh, face.half_edge);
        if pts.len() < 3 {
            continue;
        }

        let p0 = pts[0];
        for i in 1..pts.len() - 1 {
            let p1 = pts[i];
            let p2 = pts[i + 1];

            // Surface Area of triangle
            let e1 = p1 - p0;
            let e2 = p2 - p0;
            let cross = e1.cross(e2);
            let tri_area = 0.5 * cross.length();
            total_area += tri_area;

            // Signed volume of tetrahedron with origin (0,0,0)
            let det = p0.dot(p1.cross(p2));
            let tet_vol = det / 6.0;
            total_vol += tet_vol;

            // Centroid accumulator: tet centroid = (p0 + p1 + p2) / 4
            let tet_centroid = (p0 + p1 + p2) * 0.25;
            com_accum += tet_centroid * tet_vol;

            // Polyhedral simplex integrals for second-order moments
            let x0 = p0.x;
            let x1 = p1.x;
            let x2 = p2.x;
            let y0 = p0.y;
            let y1 = p1.y;
            let y2 = p2.y;
            let z0 = p0.z;
            let z1 = p1.z;
            let z2 = p2.z;

            let coeff_diag = tet_vol / 10.0;
            let coeff_cross = tet_vol / 20.0;

            int_x2 += coeff_diag * (x0 * x0 + x1 * x1 + x2 * x2 + x0 * x1 + x1 * x2 + x2 * x0);
            int_y2 += coeff_diag * (y0 * y0 + y1 * y1 + y2 * y2 + y0 * y1 + y1 * y2 + y2 * y0);
            int_z2 += coeff_diag * (z0 * z0 + z1 * z1 + z2 * z2 + z0 * z1 + z1 * z2 + z2 * z0);

            int_xy += coeff_cross
                * (2.0 * (x0 * y0 + x1 * y1 + x2 * y2)
                    + x0 * y1
                    + x1 * y0
                    + x1 * y2
                    + x2 * y1
                    + x2 * y0
                    + x0 * y2);
            int_xz += coeff_cross
                * (2.0 * (x0 * z0 + x1 * z1 + x2 * z2)
                    + x0 * z1
                    + x1 * z0
                    + x1 * z2
                    + x2 * z1
                    + x2 * z0
                    + x0 * z2);
            int_yz += coeff_cross
                * (2.0 * (y0 * z0 + y1 * z1 + y2 * z2)
                    + y0 * z1
                    + y1 * z0
                    + y1 * z2
                    + y2 * z1
                    + y2 * z0
                    + y0 * z2);
        }
    }

    let final_vol = total_vol.abs().max(1e-9);
    let center_of_mass = if total_vol.abs() > 1e-9 {
        com_accum / total_vol
    } else {
        (aabb_min + aabb_max) * 0.5
    };

    let mass = density * final_vol;

    // Inertia relative to origin
    let ixx_0 = density * (int_y2 + int_z2).abs();
    let iyy_0 = density * (int_x2 + int_z2).abs();
    let izz_0 = density * (int_x2 + int_y2).abs();
    let ixy_0 = -density * int_xy;
    let ixz_0 = -density * int_xz;
    let iyz_0 = -density * int_yz;

    // Parallel Axis Theorem (Steiner) to shift to Center of Mass:
    // I_c = I_0 - m * (r^2 * E - r (x) r)
    let cx = center_of_mass.x;
    let cy = center_of_mass.y;
    let cz = center_of_mass.z;

    let ixx_c = (ixx_0 - mass * (cy * cy + cz * cz)).max(1e-9);
    let iyy_c = (iyy_0 - mass * (cx * cx + cz * cz)).max(1e-9);
    let izz_c = (izz_0 - mass * (cx * cx + cy * cy)).max(1e-9);
    let ixy_c = ixy_0 + mass * cx * cy;
    let ixz_c = ixz_0 + mass * cx * cz;
    let iyz_c = iyz_0 + mass * cy * cz;

    // Principal Moments of Inertia via symmetric 3x3 matrix diagonalization
    let (p1, p2, p3) = diagonalize_inertia(ixx_c, iyy_c, izz_c, ixy_c, ixz_c, iyz_c);

    // Radii of Gyration: k = sqrt(I / M)
    let kx = (ixx_c / mass.max(1e-9)).sqrt();
    let ky = (iyy_c / mass.max(1e-9)).sqrt();
    let kz = (izz_c / mass.max(1e-9)).sqrt();

    CadMassProperties {
        surface_area_m2: total_area,
        volume_m3: final_vol,
        density_kg_m3: density,
        mass_kg: mass,
        center_of_mass,
        inertia_origin: [ixx_0, iyy_0, izz_0, ixy_0, ixz_0, iyz_0],
        inertia_centroid: [ixx_c, iyy_c, izz_c, ixy_c, ixz_c, iyz_c],
        principal_moments: Vec3::new(p1, p2, p3),
        radius_of_gyration: Vec3::new(kx, ky, kz),
        aabb_min,
        aabb_max,
    }
}

/// Diagonalize 3x3 symmetric inertia matrix to extract eigenvalues (principal moments)
fn diagonalize_inertia(
    ixx: f32,
    iyy: f32,
    izz: f32,
    ixy: f32,
    ixz: f32,
    iyz: f32,
) -> (f32, f32, f32) {
    // Characteristic polynomial: det(I - lambda * E) = 0
    // lambda^3 - I1 * lambda^2 + I2 * lambda - I3 = 0
    let inv1 = ixx + iyy + izz;
    let inv2 = ixx * iyy + iyy * izz + izz * ixx - ixy * ixy - ixz * ixz - iyz * iyz;
    let inv3 = ixx * (iyy * izz - iyz * iyz) - ixy * (ixy * izz - ixz * iyz)
        + ixz * (ixy * iyz - ixz * iyy);

    // Cardano formula for real roots of depressed cubic
    let p = inv1 * inv1 / 3.0 - inv2;
    let q = inv1 * (inv1 * inv1 / 13.5 - inv2 / 3.0) + inv3;

    if p <= 1e-12 {
        let avg = inv1 / 3.0;
        return (avg, avg, avg);
    }

    let sqrt_p = (p / 3.0).max(0.0).sqrt();
    let val = (q / (2.0 * sqrt_p * sqrt_p * sqrt_p)).clamp(-1.0, 1.0);
    let phi = val.acos() / 3.0;

    let root1 = inv1 / 3.0 + 2.0 * sqrt_p * phi.cos();
    let root2 = inv1 / 3.0 + 2.0 * sqrt_p * (phi + 2.0 * std::f32::consts::PI / 3.0).cos();
    let root3 = inv1 / 3.0 + 2.0 * sqrt_p * (phi + 4.0 * std::f32::consts::PI / 3.0).cos();

    let mut roots = [root1, root2, root3];
    roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    (roots[0].max(0.0), roots[1].max(0.0), roots[2].max(0.0))
}

fn get_face_vertices(mesh: &Mesh, start_he: crate::mesh::HalfEdgeKey) -> Vec<Vec3> {
    let mut pts = Vec::new();
    let mut curr = start_he;
    let mut count = 0;
    while let Some(he) = mesh.half_edges.get(curr) {
        if let Some(v) = mesh.vertices.get(he.origin) {
            pts.push(v.position);
        }
        curr = he.next;
        count += 1;
        if curr == start_he || count > mesh.half_edges.len() {
            break;
        }
    }
    pts
}
