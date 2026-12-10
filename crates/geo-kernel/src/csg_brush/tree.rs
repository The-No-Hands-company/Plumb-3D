use core_math::{EulerRot, Mat4, Quat, Vec3};

use crate::mesh::{Mesh, VertexKey};
use crate::primitives::Primitives;

use super::bsp::{polys_to_mesh, BspNode, CsgPoly};

/// Set operation applied by a CSG brush onto the accumulated solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsgOp {
    Union,
    Subtract,
    Intersect,
}

impl CsgOp {
    pub fn label(self) -> &'static str {
        match self {
            Self::Union => "Union (+)",
            Self::Subtract => "Subtract (-)",
            Self::Intersect => "Intersect (&)",
        }
    }
}

/// Primitive volume shape of a live CSG brush.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CsgBrushShape {
    Box { half_extents: Vec3 },
    Wedge { half_extents: Vec3 },
    Cylinder { radius: f32, height: f32, segments: u32 },
    Sphere { radius: f32 },
}

/// Single editable brush in a live CSG tree.
#[derive(Debug, Clone)]
pub struct CsgBrush {
    pub id: u64,
    pub name: String,
    pub op: CsgOp,
    pub shape: CsgBrushShape,
    pub center: Vec3,
    pub rotation_euler: Vec3,
    pub enabled: bool,
}

impl CsgBrush {
    pub fn new(id: u64, name: impl Into<String>, op: CsgOp, shape: CsgBrushShape, center: Vec3) -> Self {
        Self {
            id,
            name: name.into(),
            op,
            shape,
            center,
            rotation_euler: Vec3::ZERO,
            enabled: true,
        }
    }

    /// Converts this brush into world-space oriented convex polygons.
    pub fn to_polys(&self) -> Vec<CsgPoly> {
        let rot = Quat::from_euler(
            EulerRot::XYZ,
            self.rotation_euler.x,
            self.rotation_euler.y,
            self.rotation_euler.z,
        );
        let xform = Mat4::from_rotation_translation(rot, self.center);
        let mesh = match self.shape {
            CsgBrushShape::Box { half_extents: h } => {
                let mut m = Primitives::create_cube(2.0);
                for v in m.vertices.values_mut() {
                    v.position *= h;
                }
                m
            }
            CsgBrushShape::Wedge { half_extents: h } => build_wedge_mesh(h),
            CsgBrushShape::Cylinder {
                radius,
                height,
                segments,
            } => Primitives::create_cylinder(radius.max(0.05), height.max(0.05), segments.max(6)),
            CsgBrushShape::Sphere { radius } => Primitives::create_uv_sphere(radius.max(0.05), 14, 10),
        };

        let mut polys = Vec::with_capacity(mesh.faces.len());
        for fk in mesh.faces.keys() {
            let verts: Vec<Vec3> = mesh
                .face_vertices(fk)
                .into_iter()
                .map(|vk| xform.transform_point3(mesh.vertices[vk].position))
                .collect();
            if verts.len() >= 3 {
                if let Some(poly) = CsgPoly::new(verts) {
                    polys.push(poly);
                }
            }
        }
        polys
    }
}

fn build_wedge_mesh(h: Vec3) -> Mesh {
    // 5-face right-triangular prism: bottom, back (-Z), left (-X), right (+X), sloped top
    let p = [
        Vec3::new(-h.x, -h.y, -h.z), // 0 back-bottom-left
        Vec3::new(h.x, -h.y, -h.z),  // 1 back-bottom-right
        Vec3::new(h.x, -h.y, h.z),   // 2 front-bottom-right
        Vec3::new(-h.x, -h.y, h.z),  // 3 front-bottom-left
        Vec3::new(-h.x, h.y, -h.z),  // 4 back-top-left
        Vec3::new(h.x, h.y, -h.z),   // 5 back-top-right
    ];
    let faces = vec![
        vec![p[0], p[1], p[2], p[3]], // bottom
        vec![p[0], p[4], p[5], p[1]], // back
        vec![p[0], p[3], p[4]],       // left
        vec![p[1], p[5], p[2]],       // right
        vec![p[3], p[2], p[5], p[4]], // slope
    ];
    let mut mesh = Mesh::new();
    let vkeys: Vec<VertexKey> = p.iter().map(|&pos| mesh.add_vertex(pos)).collect();
    let idx_faces = [
        vec![0, 1, 2, 3],
        vec![0, 4, 5, 1],
        vec![0, 3, 4],
        vec![1, 5, 2],
        vec![3, 2, 5, 4],
    ];
    for f in idx_faces {
        let fverts: Vec<VertexKey> = f.into_iter().map(|i| vkeys[i]).collect();
        let _ = mesh.add_face(&fverts);
    }
    let _ = faces;
    mesh
}

/// Live CSG brush tree holding ordered brushes evaluated non-destructively.
#[derive(Debug, Clone, Default)]
pub struct CsgBrushTree {
    pub brushes: Vec<CsgBrush>,
    pub next_id: u64,
}

impl CsgBrushTree {
    pub fn new() -> Self {
        Self {
            brushes: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add_brush(&mut self, name: impl Into<String>, op: CsgOp, shape: CsgBrushShape, center: Vec3) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.brushes.push(CsgBrush::new(id, name, op, shape, center));
        id
    }

    /// Evaluates all enabled brushes into a single watertight triangle/polygon BMesh.
    pub fn evaluate_to_mesh(&self) -> Mesh {
        let mut active_bsp: Option<BspNode> = None;

        for brush in self.brushes.iter().filter(|b| b.enabled) {
            let polys = brush.to_polys();
            if polys.is_empty() {
                continue;
            }
            let brush_bsp = BspNode::from_polys(polys);
            active_bsp = Some(match active_bsp {
                None => match brush.op {
                    CsgOp::Union => brush_bsp,
                    CsgOp::Subtract | CsgOp::Intersect => continue,
                },
                Some(a) => match brush.op {
                    CsgOp::Union => a.union(brush_bsp),
                    CsgOp::Subtract => a.subtract(brush_bsp),
                    CsgOp::Intersect => a.intersect(brush_bsp),
                },
            });
        }

        let Some(root) = active_bsp else {
            return Mesh::new();
        };
        polys_to_mesh(&root.all_polygons())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csg_union_subtract_intersect_and_wedge() {
        let mut tree = CsgBrushTree::new();
        tree.add_brush(
            "Wall",
            CsgOp::Union,
            CsgBrushShape::Box {
                half_extents: Vec3::new(2.0, 1.5, 0.5),
            },
            Vec3::ZERO,
        );
        tree.add_brush(
            "DoorCut",
            CsgOp::Subtract,
            CsgBrushShape::Box {
                half_extents: Vec3::new(0.6, 1.0, 1.0),
            },
            Vec3::new(0.0, -0.5, 0.0),
        );
        let mesh = tree.evaluate_to_mesh();
        assert!(mesh.faces.len() > 6, "Subtract should split wall faces");
        assert!(mesh.vertices.len() >= 12);

        let mut wedge_tree = CsgBrushTree::new();
        wedge_tree.add_brush(
            "Ramp",
            CsgOp::Union,
            CsgBrushShape::Wedge {
                half_extents: Vec3::ONE,
            },
            Vec3::ZERO,
        );
        wedge_tree.add_brush(
            "Clip",
            CsgOp::Intersect,
            CsgBrushShape::Box {
                half_extents: Vec3::splat(0.8),
            },
            Vec3::ZERO,
        );
        let clipped = wedge_tree.evaluate_to_mesh();
        assert!(!clipped.faces.is_empty());
    }
}
