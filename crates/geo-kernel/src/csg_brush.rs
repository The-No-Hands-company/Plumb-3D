//! Live Half-Space / BSP Constructive Solid Geometry (CSG) Brush Tree.
//!
//! Supports Hammer / TrenchBroom-style non-destructive brush modeling with
//! Box, Wedge, Cylinder, and Sphere brushes evaluated via exact BSP polygon
//! splitting and half-space clipping before baking to a BMesh.

use core_math::{EulerRot, Mat4, Quat, Vec3};

use crate::mesh::{Mesh, VertexKey};
use crate::primitives::Primitives;

const EPS: f32 = 1e-4;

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

/// Oriented convex polygon used by the BSP CSG evaluator.
#[derive(Debug, Clone)]
pub struct CsgPoly {
    pub verts: Vec<Vec3>,
    pub normal: Vec3,
    pub d: f32,
}

impl CsgPoly {
    #[must_use]
    pub fn new(verts: Vec<Vec3>) -> Option<Self> {
        if verts.len() < 3 {
            return None;
        }
        let mut normal = Vec3::ZERO;
        for i in 0..verts.len() {
            let a = verts[i];
            let b = verts[(i + 1) % verts.len()];
            normal += (a - verts[0]).cross(b - verts[0]);
        }
        let len = normal.length();
        if len < 1e-6 {
            return None;
        }
        normal /= len;
        let d = normal.dot(verts[0]);
        Some(Self { verts, normal, d })
    }

    pub fn flipped(&self) -> Self {
        let mut verts = self.verts.clone();
        verts.reverse();
        Self {
            verts,
            normal: -self.normal,
            d: -self.d,
        }
    }
}

#[derive(Debug, Clone)]
struct BspNode {
    plane_n: Vec3,
    plane_d: f32,
    coplanar: Vec<CsgPoly>,
    front: Option<Box<BspNode>>,
    back: Option<Box<BspNode>>,
}

impl BspNode {
    fn from_polys(polys: Vec<CsgPoly>) -> Self {
        let mut node = Self {
            plane_n: polys[0].normal,
            plane_d: polys[0].d,
            coplanar: Vec::new(),
            front: None,
            back: None,
        };
        node.build(polys);
        node
    }

    fn build(&mut self, polys: Vec<CsgPoly>) {
        let mut front_list = Vec::new();
        let mut back_list = Vec::new();

        for poly in polys {
            split_poly(
                self.plane_n,
                self.plane_d,
                &poly,
                Some(&mut self.coplanar),
                &mut front_list,
                &mut back_list,
            );
        }

        if !front_list.is_empty() {
            match &mut self.front {
                Some(f) => f.build(front_list),
                None => self.front = Some(Box::new(Self::from_polys(front_list))),
            }
        }
        if !back_list.is_empty() {
            match &mut self.back {
                Some(b) => b.build(back_list),
                None => self.back = Some(Box::new(Self::from_polys(back_list))),
            }
        }
    }

    fn invert(&mut self) {
        for p in &mut self.coplanar {
            *p = p.flipped();
        }
        self.plane_n = -self.plane_n;
        self.plane_d = -self.plane_d;
        if let Some(f) = &mut self.front {
            f.invert();
        }
        if let Some(b) = &mut self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    fn clip_polys(&self, polys: Vec<CsgPoly>) -> Vec<CsgPoly> {
        let mut front = Vec::new();
        let mut back = Vec::new();
        for poly in polys {
            split_poly(
                self.plane_n,
                self.plane_d,
                &poly,
                None,
                &mut front,
                &mut back,
            );
        }
        let mut out = match &self.front {
            Some(f) => f.clip_polys(front),
            None => front,
        };
        if let Some(b) = &self.back {
            out.extend(b.clip_polys(back));
        }
        out
    }

    fn clip_to(&mut self, bsp: &BspNode) {
        self.coplanar = bsp.clip_polys(std::mem::take(&mut self.coplanar));
        if let Some(f) = &mut self.front {
            f.clip_to(bsp);
        }
        if let Some(b) = &mut self.back {
            b.clip_to(bsp);
        }
    }

    fn all_polygons(&self) -> Vec<CsgPoly> {
        let mut out = self.coplanar.clone();
        if let Some(f) = &self.front {
            out.extend(f.all_polygons());
        }
        if let Some(b) = &self.back {
            out.extend(b.all_polygons());
        }
        out
    }

    fn union(mut self, mut other: Self) -> Self {
        self.clip_to(&other);
        other.clip_to(&self);
        other.invert();
        other.clip_to(&self);
        other.invert();
        self.build(other.all_polygons());
        self
    }

    fn subtract(mut self, mut other: Self) -> Self {
        self.invert();
        self.clip_to(&other);
        other.clip_to(&self);
        other.invert();
        other.clip_to(&self);
        other.invert();
        self.build(other.all_polygons());
        self.invert();
        self
    }

    fn intersect(mut self, mut other: Self) -> Self {
        self.invert();
        other.clip_to(&self);
        other.invert();
        self.clip_to(&other);
        other.clip_to(&self);
        self.build(other.all_polygons());
        self.invert();
        self
    }
}

fn split_poly(
    plane_n: Vec3,
    plane_d: f32,
    poly: &CsgPoly,
    coplanar_out: Option<&mut Vec<CsgPoly>>,
    front: &mut Vec<CsgPoly>,
    back: &mut Vec<CsgPoly>,
) {
    const COPLANAR: u8 = 0;
    const FRONT: u8 = 1;
    const BACK: u8 = 2;
    const SPANNING: u8 = 3;

    let mut poly_type = 0u8;
    let mut types = Vec::with_capacity(poly.verts.len());
    for &v in &poly.verts {
        let t = plane_n.dot(v) - plane_d;
        let vt = if t < -EPS {
            BACK
        } else if t > EPS {
            FRONT
        } else {
            COPLANAR
        };
        poly_type |= vt;
        types.push(vt);
    }

    match poly_type {
        COPLANAR => {
            if let Some(out) = coplanar_out {
                out.push(poly.clone());
            } else if plane_n.dot(poly.normal) > 0.0 {
                front.push(poly.clone());
            } else {
                back.push(poly.clone());
            }
        }
        FRONT => front.push(poly.clone()),
        BACK => back.push(poly.clone()),
        SPANNING => {
            let mut f = Vec::new();
            let mut b = Vec::new();
            let n = poly.verts.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let ti = types[i];
                let tj = types[j];
                let vi = poly.verts[i];
                let vj = poly.verts[j];
                if ti != BACK {
                    f.push(vi);
                }
                if ti != FRONT {
                    b.push(vi);
                }
                if (ti | tj) == SPANNING {
                    let denom = plane_n.dot(vj - vi);
                    if denom.abs() > 1e-8 {
                        let t = ((plane_d - plane_n.dot(vi)) / denom).clamp(0.0, 1.0);
                        let mid = vi.lerp(vj, t);
                        f.push(mid);
                        b.push(mid);
                    }
                }
            }
            if let Some(fp) = CsgPoly::new(f) {
                front.push(fp);
            }
            if let Some(bp) = CsgPoly::new(b) {
                back.push(bp);
            }
        }
        _ => {}
    }
}

fn polys_to_mesh(polys: &[CsgPoly]) -> Mesh {
    let mut mesh = Mesh::new();
    let mut positions: Vec<(Vec3, VertexKey)> = Vec::new();
    let weld_eps_sq = 1e-6_f32;

    let mut get_or_add = |p: Vec3, m: &mut Mesh| -> VertexKey {
        for &(existing, vk) in &positions {
            if (existing - p).length_squared() < weld_eps_sq {
                return vk;
            }
        }
        let vk = m.add_vertex(p);
        positions.push((p, vk));
        vk
    };

    for poly in polys {
        let mut fverts: Vec<VertexKey> = Vec::with_capacity(poly.verts.len());
        for &p in &poly.verts {
            let vk = get_or_add(p, &mut mesh);
            if fverts.last().copied() != Some(vk) {
                fverts.push(vk);
            }
        }
        if fverts.len() >= 3 && fverts.first() == fverts.last() {
            fverts.pop();
        }
        if fverts.len() >= 3 {
            let _ = mesh.add_face(&fverts);
        }
    }
    mesh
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
