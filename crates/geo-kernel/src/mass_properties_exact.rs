//! Exact `f64` divergence-theorem mass properties & watertightness certification (Blueprint Phase 2).

use crate::mesh::Mesh;
use crate::mesh_invariants::TopologyViolation;

/// Certified geometric & topological health report for manufacturing / STEP / 3MF export.
#[derive(Debug, Clone)]
pub struct CertifiedMassReport {
    pub is_watertight: bool,
    pub invariants_ok: bool,
    pub violation: Option<TopologyViolation>,
    pub boundary_edge_count: usize,
    pub non_manifold_edge_count: usize,
    pub signed_volume: f64,
    pub surface_area: f64,
    pub centroid: [f64; 3],
}

impl Mesh {
    /// Computes `f64` divergence-theorem signed volume, surface area, and centroid alongside
    /// watertightness & topological invariant certification.
    #[must_use]
    pub fn compute_certified_mass_properties(&self) -> CertifiedMassReport {
        let violation = self.verify_invariants().err();
        let invariants_ok = violation.is_none();
        let boundary_edge_count = self.select_boundary_edges().len();
        let non_manifold_edge_count = self.select_non_manifold_edges().len();

        let mut total_area = 0.0_f64;
        let mut vol6 = 0.0_f64;
        let mut weighted_centroid = [0.0_f64; 3];

        for fk in self.faces.keys() {
            let verts = self.face_vertices(fk);
            if verts.len() < 3 {
                continue;
            }
            let p0 = self.vertices[verts[0]].position;
            let a = [p0.x as f64, p0.y as f64, p0.z as f64];

            for i in 1..(verts.len() - 1) {
                let pb = self.vertices[verts[i]].position;
                let pc = self.vertices[verts[i + 1]].position;
                let b = [pb.x as f64, pb.y as f64, pb.z as f64];
                let c = [pc.x as f64, pc.y as f64, pc.z as f64];

                let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let cross = [
                    ab[1] * ac[2] - ab[2] * ac[1],
                    ab[2] * ac[0] - ab[0] * ac[2],
                    ab[0] * ac[1] - ab[1] * ac[0],
                ];
                let area2 = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
                total_area += 0.5 * area2;

                // Signed tetrahedron volume * 6 = a . (b x c)
                let bx_c = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                let v6 = a[0] * bx_c[0] + a[1] * bx_c[1] + a[2] * bx_c[2];
                vol6 += v6;
                for k in 0..3 {
                    weighted_centroid[k] += v6 * 0.25 * (a[k] + b[k] + c[k]);
                }
            }
        }

        let signed_volume = vol6 / 6.0;
        let centroid = if vol6.abs() > 1e-12 {
            [
                weighted_centroid[0] / vol6,
                weighted_centroid[1] / vol6,
                weighted_centroid[2] / vol6,
            ]
        } else {
            [0.0, 0.0, 0.0]
        };

        let is_watertight = invariants_ok
            && boundary_edge_count == 0
            && non_manifold_edge_count == 0
            && signed_volume > 0.0
            && !self.faces.is_empty();

        CertifiedMassReport {
            is_watertight,
            invariants_ok,
            violation,
            boundary_edge_count,
            non_manifold_edge_count,
            signed_volume,
            surface_area: total_area,
            centroid,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Primitives;

    #[test]
    fn test_compute_certified_mass_properties_when_unit_cube_should_certify_watertight_and_exact_volume(
    ) {
        let cube = Primitives::create_cube(2.0);
        let report = cube.compute_certified_mass_properties();
        assert!(report.is_watertight);
        assert!(report.invariants_ok);
        assert_eq!(report.boundary_edge_count, 0);
        assert_eq!(report.non_manifold_edge_count, 0);
        assert!((report.signed_volume - 8.0).abs() < 1e-5);
        assert!((report.surface_area - 24.0).abs() < 1e-5);
    }

    #[test]
    fn test_compute_certified_mass_properties_when_open_plane_should_not_be_watertight() {
        let plane = Primitives::create_plane(2.0, 2.0, 1, 1);
        let report = plane.compute_certified_mass_properties();
        assert!(!report.is_watertight);
        assert_eq!(report.boundary_edge_count, 4);
    }
}
