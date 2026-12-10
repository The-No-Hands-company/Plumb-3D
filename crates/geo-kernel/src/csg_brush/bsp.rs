use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};

const EPS: f32 = 1e-4;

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
pub(super) struct BspNode {
    plane_n: Vec3,
    plane_d: f32,
    coplanar: Vec<CsgPoly>,
    front: Option<Box<BspNode>>,
    back: Option<Box<BspNode>>,
}

impl BspNode {
    pub(super) fn from_polys(polys: Vec<CsgPoly>) -> Self {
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

    pub(super) fn all_polygons(&self) -> Vec<CsgPoly> {
        let mut out = self.coplanar.clone();
        if let Some(f) = &self.front {
            out.extend(f.all_polygons());
        }
        if let Some(b) = &self.back {
            out.extend(b.all_polygons());
        }
        out
    }

    pub(super) fn union(mut self, mut other: Self) -> Self {
        self.clip_to(&other);
        other.clip_to(&self);
        other.invert();
        other.clip_to(&self);
        other.invert();
        self.build(other.all_polygons());
        self
    }

    pub(super) fn subtract(mut self, mut other: Self) -> Self {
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

    pub(super) fn intersect(mut self, mut other: Self) -> Self {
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

pub(super) fn polys_to_mesh(polys: &[CsgPoly]) -> Mesh {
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

