use super::types::{CellHandle, HalfFaceMesh, VertexHandle};
use core_math::Vec3;

/// Builder producing canonical 3D polyhedral cells in a HalfFaceMesh
pub struct HalfFaceBuilder;

impl HalfFaceBuilder {
    /// Constructs a single 4-node tetrahedral 3D volumetric cell
    pub fn create_tetrahedron(
        p0: Vec3,
        p1: Vec3,
        p2: Vec3,
        p3: Vec3,
    ) -> (HalfFaceMesh, CellHandle) {
        let mut mesh = HalfFaceMesh::new();

        let v0 = mesh.add_vertex(p0);
        let v1 = mesh.add_vertex(p1);
        let v2 = mesh.add_vertex(p2);
        let v3 = mesh.add_vertex(p3);

        // Edges: (0-1), (1-2), (2-0), (0-3), (1-3), (2-3)
        let (e01, e10) = mesh.add_edge(v0, v1);
        let (e12, e21) = mesh.add_edge(v1, v2);
        let (e20, e02) = mesh.add_edge(v2, v0);
        let (e03, e30) = mesh.add_edge(v0, v3);
        let (e13, e31) = mesh.add_edge(v1, v3);
        let (e23, e32) = mesh.add_edge(v2, v3);

        // Face 0: bottom triangle (0, 2, 1) outward normal down
        let (f0_out, _f0_in) = mesh.add_face(vec![e02, e21, e10], vec![e01, e12, e20]);
        // Face 1: side triangle (0, 1, 3)
        let (f1_out, _f1_in) = mesh.add_face(vec![e01, e13, e30], vec![e03, e31, e10]);
        // Face 2: side triangle (1, 2, 3)
        let (f2_out, _f2_in) = mesh.add_face(vec![e12, e23, e31], vec![e13, e32, e21]);
        // Face 3: side triangle (2, 0, 3)
        let (f3_out, _f3_in) = mesh.add_face(vec![e20, e03, e32], vec![e23, e30, e02]);

        let cell = mesh.add_cell(vec![f0_out, f1_out, f2_out, f3_out]);

        // Compute exact tetrahedral volume: 1/6 |det(p1-p0, p2-p0, p3-p0)|
        let vol = (p1 - p0).cross(p2 - p0).dot(p3 - p0).abs() / 6.0;
        mesh.cells[cell.0 as usize].volume = vol;

        (mesh, cell)
    }

    /// Constructs a single axis-aligned hexahedral (brick/cube) 3D volumetric cell
    pub fn create_hexahedron(min: Vec3, max: Vec3) -> (HalfFaceMesh, CellHandle) {
        let mut mesh = HalfFaceMesh::new();

        // 8 Vertices
        let v0 = mesh.add_vertex(Vec3::new(min.x, min.y, min.z));
        let v1 = mesh.add_vertex(Vec3::new(max.x, min.y, min.z));
        let v2 = mesh.add_vertex(Vec3::new(max.x, max.y, min.z));
        let v3 = mesh.add_vertex(Vec3::new(min.x, max.y, min.z));
        let v4 = mesh.add_vertex(Vec3::new(min.x, min.y, max.z));
        let v5 = mesh.add_vertex(Vec3::new(max.x, min.y, max.z));
        let v6 = mesh.add_vertex(Vec3::new(max.x, max.y, max.z));
        let v7 = mesh.add_vertex(Vec3::new(min.x, max.y, max.z));

        let cell = Self::add_hexahedral_cell(&mut mesh, [v0, v1, v2, v3, v4, v5, v6, v7]);
        let size = max - min;
        mesh.cells[cell.0 as usize].volume = size.x.abs() * size.y.abs() * size.z.abs();

        (mesh, cell)
    }

    /// Adds a hexahedral cell defined by 8 vertices (v0..v3 bottom CCW, v4..v7 top CCW)
    pub fn add_hexahedral_cell(mesh: &mut HalfFaceMesh, v: [VertexHandle; 8]) -> CellHandle {
        // 6 Faces with outward half-faces:
        // Bottom (-Z): (0, 3, 2, 1)
        let f_bot = mesh.add_polygon_half_face(&[v[0], v[3], v[2], v[1]]);
        // Top (+Z): (4, 5, 6, 7)
        let f_top = mesh.add_polygon_half_face(&[v[4], v[5], v[6], v[7]]);
        // Front (-Y): (0, 1, 5, 4)
        let f_front = mesh.add_polygon_half_face(&[v[0], v[1], v[5], v[4]]);
        // Back (+Y): (3, 7, 6, 2)
        let f_back = mesh.add_polygon_half_face(&[v[3], v[7], v[6], v[2]]);
        // Left (-X): (0, 4, 7, 3)
        let f_left = mesh.add_polygon_half_face(&[v[0], v[4], v[7], v[3]]);
        // Right (+X): (1, 2, 6, 5)
        let f_right = mesh.add_polygon_half_face(&[v[1], v[2], v[6], v[5]]);

        mesh.add_cell(vec![f_bot, f_top, f_front, f_back, f_left, f_right])
    }

    /// Constructs two connected hexahedra sharing an internal face to verify half-face twin pairing
    pub fn create_two_connected_hexahedra() -> HalfFaceMesh {
        let mut mesh = HalfFaceMesh::new();

        // 12 vertices: left cube (-1 to 0), right cube (0 to 1)
        let v0 = mesh.add_vertex(Vec3::new(-1.0, -0.5, -0.5));
        let v1 = mesh.add_vertex(Vec3::new(0.0, -0.5, -0.5)); // shared
        let v2 = mesh.add_vertex(Vec3::new(0.0, 0.5, -0.5)); // shared
        let v3 = mesh.add_vertex(Vec3::new(-1.0, 0.5, -0.5));
        let v4 = mesh.add_vertex(Vec3::new(-1.0, -0.5, 0.5));
        let v5 = mesh.add_vertex(Vec3::new(0.0, -0.5, 0.5)); // shared
        let v6 = mesh.add_vertex(Vec3::new(0.0, 0.5, 0.5)); // shared
        let v7 = mesh.add_vertex(Vec3::new(-1.0, 0.5, 0.5));

        // Right cube unique vertices
        let v8 = mesh.add_vertex(Vec3::new(1.0, -0.5, -0.5));
        let v9 = mesh.add_vertex(Vec3::new(1.0, 0.5, -0.5));
        let v10 = mesh.add_vertex(Vec3::new(1.0, -0.5, 0.5));
        let v11 = mesh.add_vertex(Vec3::new(1.0, 0.5, 0.5));

        // Add Left Hexahedron
        Self::add_hexahedral_cell(&mut mesh, [v0, v1, v2, v3, v4, v5, v6, v7]);

        // Add Right Hexahedron sharing the middle vertices [v1, v8, v9, v2, v5, v10, v11, v6]
        Self::add_hexahedral_cell(&mut mesh, [v1, v8, v9, v2, v5, v10, v11, v6]);

        mesh
    }
}
