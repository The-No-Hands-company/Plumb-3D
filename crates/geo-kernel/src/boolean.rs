use crate::mesh::{Mesh, MeshError, VertexKey};
use crate::tnp::{ProvenanceId, ProvenanceTable};
use core_math::{Ray, Vec2, Vec3};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp {
    Union,
    Difference,
    Intersection,
}

const PLANE_EPSILON: f32 = 1e-5;

#[derive(Debug, Clone, Copy)]
pub struct BspVertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: [f32; 4],
    pub sculpt_mask: f32,
    pub crease_weight: f32,
}

impl BspVertex {
    pub fn new(pos: Vec3, normal: Vec3, uv: Vec2) -> Self {
        Self {
            pos,
            normal,
            uv,
            color: [1.0, 1.0, 1.0, 1.0],
            sculpt_mask: 0.0,
            crease_weight: 0.0,
        }
    }

    #[must_use]
    pub fn with_attributes(
        pos: Vec3,
        normal: Vec3,
        uv: Vec2,
        color: [f32; 4],
        sculpt_mask: f32,
        crease_weight: f32,
    ) -> Self {
        Self {
            pos,
            normal,
            uv,
            color,
            sculpt_mask,
            crease_weight,
        }
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            pos: self.pos + (other.pos - self.pos) * t,
            normal: (self.normal + (other.normal - self.normal) * t).normalize(),
            uv: self.uv + (other.uv - self.uv) * t,
            color: [
                self.color[0] + (other.color[0] - self.color[0]) * t,
                self.color[1] + (other.color[1] - self.color[1]) * t,
                self.color[2] + (other.color[2] - self.color[2]) * t,
                self.color[3] + (other.color[3] - self.color[3]) * t,
            ],
            sculpt_mask: self.sculpt_mask + (other.sculpt_mask - self.sculpt_mask) * t,
            crease_weight: self.crease_weight + (other.crease_weight - self.crease_weight) * t,
        }
    }

    pub fn flip(&mut self) {
        self.normal = -self.normal;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BspPlane {
    pub normal: Vec3,
    pub w: f32,
}

impl BspPlane {
    #[must_use]
    pub fn from_points(a: Vec3, b: Vec3, c: Vec3) -> Option<Self> {
        let n = (b - a).cross(c - a);
        let len = n.length();
        if len < 1e-7 {
            return None;
        }
        let normal = n / len;
        let w = normal.dot(a);
        Some(Self { normal, w })
    }

    pub fn flip(&mut self) {
        self.normal = -self.normal;
        self.w = -self.w;
    }

    pub fn split_polygon(
        &self,
        polygon: &BspPolygon,
        coplanar_front: &mut Vec<BspPolygon>,
        coplanar_back: &mut Vec<BspPolygon>,
        front: &mut Vec<BspPolygon>,
        back: &mut Vec<BspPolygon>,
    ) {
        const COPLANAR: u8 = 0;
        const FRONT: u8 = 1;
        const BACK: u8 = 2;
        const SPANNING: u8 = 3;

        let mut polygon_type = 0;
        let mut types = Vec::with_capacity(polygon.vertices.len());

        for v in &polygon.vertices {
            let t = self.normal.dot(v.pos) - self.w;
            let v_type = if t < -PLANE_EPSILON {
                BACK
            } else if t > PLANE_EPSILON {
                FRONT
            } else {
                COPLANAR
            };
            polygon_type |= v_type;
            types.push(v_type);
        }

        match polygon_type {
            COPLANAR => {
                if self.normal.dot(polygon.plane.normal) > 0.0 {
                    coplanar_front.push(polygon.clone());
                } else {
                    coplanar_back.push(polygon.clone());
                }
            }
            FRONT => front.push(polygon.clone()),
            BACK => back.push(polygon.clone()),
            SPANNING => {
                let (mut f_verts, mut b_verts) = (Vec::new(), Vec::new());
                let n = polygon.vertices.len();
                for i in 0..n {
                    let j = (i + 1) % n;
                    let (ti, tj) = (types[i], types[j]);
                    let (vi, vj) = (&polygon.vertices[i], &polygon.vertices[j]);

                    if ti != BACK {
                        f_verts.push(*vi);
                    }
                    if ti != FRONT {
                        b_verts.push(*vi);
                    }
                    if (ti | tj) == SPANNING {
                        let denom = self.normal.dot(vj.pos - vi.pos);
                        if denom.abs() > 1e-8 {
                            let t = ((self.w - self.normal.dot(vi.pos)) / denom).clamp(0.0, 1.0);
                            let v = vi.lerp(vj, t);
                            f_verts.push(v);
                            b_verts.push(v);
                        }
                    }
                }
                if f_verts.len() >= 3 {
                    if let Some(mut p) = BspPolygon::from_vertices(f_verts) {
                        p.material_id = polygon.material_id;
                        p.provenance_id = polygon.provenance_id;
                        front.push(p);
                    }
                }
                if b_verts.len() >= 3 {
                    if let Some(mut p) = BspPolygon::from_vertices(b_verts) {
                        p.material_id = polygon.material_id;
                        p.provenance_id = polygon.provenance_id;
                        back.push(p);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct BspPolygon {
    pub vertices: Vec<BspVertex>,
    pub plane: BspPlane,
    pub material_id: u32,
    pub provenance_id: ProvenanceId,
}

impl BspPolygon {
    #[must_use]
    pub fn from_vertices(vertices: Vec<BspVertex>) -> Option<Self> {
        if vertices.len() < 3 {
            return None;
        }
        let p0 = vertices[0].pos;
        let mut plane = None;
        for i in 1..(vertices.len() - 1) {
            let p1 = vertices[i].pos;
            let p2 = vertices[i + 1].pos;
            if let Some(pl) = BspPlane::from_points(p0, p1, p2) {
                plane = Some(pl);
                break;
            }
        }
        let plane = plane?;
        if Self::polygon_area(&vertices) < 1e-7 {
            return None;
        }
        Some(Self {
            vertices,
            plane,
            material_id: 0,
            provenance_id: ProvenanceId(0),
        })
    }

    pub fn polygon_area(vertices: &[BspVertex]) -> f32 {
        if vertices.len() < 3 {
            return 0.0;
        }
        let p0 = vertices[0].pos;
        let mut total = Vec3::ZERO;
        for i in 1..(vertices.len() - 1) {
            let p1 = vertices[i].pos;
            let p2 = vertices[i + 1].pos;
            total += (p1 - p0).cross(p2 - p0);
        }
        0.5 * total.length()
    }

    pub fn flip(&mut self) {
        self.vertices.reverse();
        for v in &mut self.vertices {
            v.flip();
        }
        self.plane.flip();
    }
}

#[derive(Debug, Default)]
pub struct BspNode {
    pub plane: Option<BspPlane>,
    pub front: Option<Box<BspNode>>,
    pub back: Option<Box<BspNode>>,
    pub polygons: Vec<BspPolygon>,
}

impl BspNode {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_polygons(polygons: Vec<BspPolygon>) -> Self {
        let mut node = Self::new();
        node.build(polygons);
        node
    }

    pub fn invert(&mut self) {
        for p in &mut self.polygons {
            p.flip();
        }
        if let Some(pl) = &mut self.plane {
            pl.flip();
        }
        if let Some(f) = &mut self.front {
            f.invert();
        }
        if let Some(b) = &mut self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    pub fn clip_polygons(&self, polygons: &[BspPolygon]) -> Vec<BspPolygon> {
        let plane = match &self.plane {
            Some(pl) => pl,
            None => return polygons.to_vec(),
        };

        let mut cp_f = Vec::new();
        let mut cp_b = Vec::new();
        let mut f = Vec::new();
        let mut b = Vec::new();

        for poly in polygons {
            plane.split_polygon(poly, &mut cp_f, &mut cp_b, &mut f, &mut b);
        }

        let mut res_f = if let Some(front) = &self.front {
            front.clip_polygons(&f)
        } else {
            f
        };

        let res_b = if let Some(back) = &self.back {
            back.clip_polygons(&b)
        } else {
            Vec::new()
        };

        res_f.extend(cp_f);
        res_f.extend(res_b);
        res_f
    }

    pub fn clip_to(&mut self, other: &BspNode) {
        self.polygons = other.clip_polygons(&self.polygons);
        if let Some(front) = &mut self.front {
            front.clip_to(other);
        }
        if let Some(back) = &mut self.back {
            back.clip_to(other);
        }
    }

    pub fn all_polygons(&self, out: &mut Vec<BspPolygon>) {
        out.extend(self.polygons.clone());
        if let Some(front) = &self.front {
            front.all_polygons(out);
        }
        if let Some(back) = &self.back {
            back.all_polygons(out);
        }
    }

    pub fn build(&mut self, polygons: Vec<BspPolygon>) {
        if polygons.is_empty() {
            return;
        }

        let plane = *self.plane.get_or_insert(polygons[0].plane);

        let mut cp_f = Vec::new();
        let mut cp_b = Vec::new();
        let mut f = Vec::new();
        let mut b = Vec::new();

        for poly in &polygons {
            plane.split_polygon(poly, &mut cp_f, &mut cp_b, &mut f, &mut b);
        }

        self.polygons.extend(cp_f);
        self.polygons.extend(cp_b);

        if !f.is_empty() {
            self.front
                .get_or_insert_with(|| Box::new(BspNode::new()))
                .build(f);
        }
        if !b.is_empty() {
            self.back
                .get_or_insert_with(|| Box::new(BspNode::new()))
                .build(b);
        }
    }
}

impl Mesh {
    /// Test whether a 3D point is strictly inside a closed, watertight 2-manifold mesh.
    /// Uses 3D Jordan ray intersection parity with jittered rays to prevent edge grazing.
    pub fn is_point_inside(&self, point: Vec3) -> bool {
        let aabb = self.compute_aabb();
        if point.x < aabb.min.x
            || point.x > aabb.max.x
            || point.y < aabb.min.y
            || point.y > aabb.max.y
            || point.z < aabb.min.z
            || point.z > aabb.max.z
        {
            return false;
        }

        let ray_dir = Vec3::new(1.0, 0.000137, 0.000259).normalize();
        let ray = Ray::new(point, ray_dir);
        let mut hit_count = 0;

        for (fk, _) in &self.faces {
            let v_keys = self.face_vertices(fk);
            if v_keys.len() < 3 {
                continue;
            }

            let p0 = self.vertices[v_keys[0]].position;
            for i in 1..(v_keys.len() - 1) {
                let p1 = self.vertices[v_keys[i]].position;
                let p2 = self.vertices[v_keys[i + 1]].position;

                let edge1 = p1 - p0;
                let edge2 = p2 - p0;
                let h = ray.direction.cross(edge2);
                let a = edge1.dot(h);

                if a.abs() < 1e-7 {
                    continue;
                }

                let f = 1.0 / a;
                let s = ray.origin - p0;
                let u = f * s.dot(h);
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }

                let q = s.cross(edge1);
                let v = f * ray.direction.dot(q);
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }

                let t = f * edge2.dot(q);
                if t > 1e-5 {
                    hit_count += 1;
                }
            }
        }

        hit_count % 2 == 1
    }

    /// Convert mesh into a list of planar BSP polygons (preserving convex quads).
    pub fn to_bsp_polygons(&self) -> Vec<BspPolygon> {
        self.to_bsp_polygons_with_provenance(&ProvenanceTable::default())
    }

    #[must_use]
    pub fn to_bsp_polygons_with_provenance(&self, provenance: &ProvenanceTable) -> Vec<BspPolygon> {
        let mut polygons = Vec::new();
        for (fk, face) in &self.faces {
            let v_keys = self.face_vertices(fk);
            if v_keys.len() < 3 {
                continue;
            }
            let pid = provenance.face_to_id.get(&fk).copied().unwrap_or(ProvenanceId(0));
            let verts: Vec<BspVertex> = v_keys
                .iter()
                .map(|&vk| {
                    let v = &self.vertices[vk];
                    BspVertex::with_attributes(
                        v.position,
                        v.normal,
                        v.uv,
                        v.color,
                        v.sculpt_mask,
                        v.crease_weight,
                    )
                })
                .collect();

            if verts.len() <= 4 {
                if let Some(mut poly) = BspPolygon::from_vertices(verts.clone()) {
                    poly.material_id = face.material_id;
                    poly.provenance_id = pid;
                    polygons.push(poly);
                    continue;
                }
            }
            for i in 1..(verts.len() - 1) {
                let tri = vec![verts[0], verts[i], verts[i + 1]];
                if let Some(mut poly) = BspPolygon::from_vertices(tri) {
                    poly.material_id = face.material_id;
                    poly.provenance_id = pid;
                    polygons.push(poly);
                }
            }
        }
        polygons
    }

    /// Reconstruct a manifold mesh from BSP polygons with O(1) vertex welding and degenerate culling.
    #[must_use = "handle or propagate the result"]
    pub fn from_bsp_polygons(polygons: &[BspPolygon]) -> Result<Mesh, MeshError> {
        Self::from_bsp_polygons_with_provenance(polygons).map(|(m, _)| m)
    }

    /// Reconstructs a manifold mesh and its propagated [`ProvenanceTable`] from BSP polygons.
    #[must_use = "handle or propagate the result"]
    pub fn from_bsp_polygons_with_provenance(
        polygons: &[BspPolygon],
    ) -> Result<(Mesh, ProvenanceTable), MeshError> {
        let mut mesh = Mesh::new();
        let mut provenance = ProvenanceTable::new();
        let mut pos_map: HashMap<(i32, i32, i32), VertexKey> = HashMap::new();
        let quantize = |p: Vec3| -> (i32, i32, i32) {
            (
                (p.x * 10000.0).round() as i32,
                (p.y * 10000.0).round() as i32,
                (p.z * 10000.0).round() as i32,
            )
        };

        for poly in polygons {
            if poly.vertices.len() < 3 {
                continue;
            }
            if poly.vertices.len() <= 4 {
                let mut vks = Vec::with_capacity(poly.vertices.len());
                for v in &poly.vertices {
                    let key = quantize(v.pos);
                    let vk = *pos_map.entry(key).or_insert_with(|| {
                        let k = mesh.add_vertex_with_uv(v.pos, v.uv);
                        if let Some(mv) = mesh.vertices.get_mut(k) {
                            mv.color = v.color;
                            mv.sculpt_mask = v.sculpt_mask;
                            mv.crease_weight = v.crease_weight;
                        }
                        k
                    });
                    if vks.last().copied() != Some(vk) {
                        vks.push(vk);
                    }
                }
                if vks.len() > 1 && vks.first() == vks.last() {
                    vks.pop();
                }
                if vks.len() >= 3 {
                    let mut unique = true;
                    for a in 0..vks.len() {
                        for b in (a + 1)..vks.len() {
                            if vks[a] == vks[b] {
                                unique = false;
                                break;
                            }
                        }
                    }
                    if unique {
                        if let Ok(fk) = mesh.add_face(&vks) {
                            if let Some(f) = mesh.faces.get_mut(fk) {
                                f.material_id = poly.material_id;
                            }
                            if poly.provenance_id != ProvenanceId(0) {
                                provenance.face_to_id.insert(fk, poly.provenance_id);
                            }
                        }
                        continue;
                    }
                }
            }

            let n = poly.vertices.len();
            for i in 1..(n - 1) {
                let tri = [poly.vertices[0], poly.vertices[i], poly.vertices[i + 1]];
                let mut tri_keys = Vec::with_capacity(3);
                for v in &tri {
                    let key = quantize(v.pos);
                    let vk = *pos_map.entry(key).or_insert_with(|| {
                        let k = mesh.add_vertex_with_uv(v.pos, v.uv);
                        if let Some(mv) = mesh.vertices.get_mut(k) {
                            mv.color = v.color;
                            mv.sculpt_mask = v.sculpt_mask;
                            mv.crease_weight = v.crease_weight;
                        }
                        k
                    });
                    if tri_keys.last().copied() != Some(vk) {
                        tri_keys.push(vk);
                    }
                }
                if tri_keys.len() == 3 && tri_keys[0] != tri_keys[2] {
                    let p0 = mesh.vertices[tri_keys[0]].position;
                    let p1 = mesh.vertices[tri_keys[1]].position;
                    let p2 = mesh.vertices[tri_keys[2]].position;
                    if (p1 - p0).cross(p2 - p0).length_squared() > 1e-10 {
                        if let Ok(fk) = mesh.add_face(&tri_keys) {
                            if let Some(f) = mesh.faces.get_mut(fk) {
                                f.material_id = poly.material_id;
                            }
                            if poly.provenance_id != ProvenanceId(0) {
                                provenance.face_to_id.insert(fk, poly.provenance_id);
                            }
                        }
                    }
                }
            }
        }

        let _ = mesh.clean_degenerate_geometry(1e-6, 1e-4);
        provenance.face_to_id.retain(|fk, _| mesh.faces.contains_key(*fk));
        mesh.update_normals();
        Ok((mesh, provenance))
    }

    /// Constructive Solid Geometry (CSG) Boolean operation between self (A) and other (B).
    /// Hardened BSP-tree engine: watertight clipping, coplanar face handling, seam welding.
    #[must_use = "handle or propagate the result"]
    pub fn boolean(&self, other: &Mesh, op: BooleanOp) -> Result<Mesh, MeshError> {
        self.boolean_with_provenance(
            other,
            op,
            &ProvenanceTable::default(),
            &ProvenanceTable::default(),
        )
        .map(|(m, _)| m)
    }

    /// CSG Boolean operation propagating face [`ProvenanceTable`] lineage from both operands.
    #[must_use = "handle or propagate the result"]
    pub fn boolean_with_provenance(
        &self,
        other: &Mesh,
        op: BooleanOp,
        prov_a: &ProvenanceTable,
        prov_b: &ProvenanceTable,
    ) -> Result<(Mesh, ProvenanceTable), MeshError> {
        if self.faces.is_empty() {
            return match op {
                BooleanOp::Union => Ok((other.clone(), prov_b.clone())),
                _ => Ok((Mesh::new(), ProvenanceTable::new())),
            };
        }
        if other.faces.is_empty() {
            return match op {
                BooleanOp::Union | BooleanOp::Difference => Ok((self.clone(), prov_a.clone())),
                BooleanOp::Intersection => Ok((Mesh::new(), ProvenanceTable::new())),
            };
        }

        let aabb_a = self.compute_aabb();
        let aabb_b = other.compute_aabb();

        // Check if bounding boxes overlap with epsilon margin
        let margin = 1e-4;
        let overlaps = aabb_a.min.x <= aabb_b.max.x + margin
            && aabb_a.max.x >= aabb_b.min.x - margin
            && aabb_a.min.y <= aabb_b.max.y + margin
            && aabb_a.max.y >= aabb_b.min.y - margin
            && aabb_a.min.z <= aabb_b.max.z + margin
            && aabb_a.max.z >= aabb_b.min.z - margin;

        if !overlaps {
            return match op {
                BooleanOp::Union => {
                    let mut res = self.clone();
                    let mut out_prov = prov_a.clone();
                    for (fk, _) in &other.faces {
                        let v_keys = other.face_vertices(fk);
                        let mut new_vks = Vec::with_capacity(v_keys.len());
                        for vk in v_keys {
                            let v = &other.vertices[vk];
                            new_vks.push(res.add_vertex_with_uv(v.position, v.uv));
                        }
                        if let Ok(new_fk) = res.add_face(&new_vks) {
                            if let Some(&pid) = prov_b.face_to_id.get(&fk) {
                                out_prov.face_to_id.insert(new_fk, pid);
                            }
                        }
                    }
                    res.update_normals();
                    Ok((res, out_prov))
                }
                BooleanOp::Difference => Ok((self.clone(), prov_a.clone())),
                BooleanOp::Intersection => Ok((Mesh::new(), ProvenanceTable::new())),
            };
        }

        // Check if other is nested entirely inside self without boundary contact
        let b_inside_a = aabb_b.min.x > aabb_a.min.x + margin
            && aabb_b.max.x < aabb_a.max.x - margin
            && aabb_b.min.y > aabb_a.min.y + margin
            && aabb_b.max.y < aabb_a.max.y - margin
            && aabb_b.min.z > aabb_a.min.z + margin
            && aabb_b.max.z < aabb_a.max.z - margin;

        if b_inside_a {
            match op {
                BooleanOp::Union => return Ok((self.clone(), prov_a.clone())),
                BooleanOp::Difference => {
                    let mut res = self.clone();
                    let mut out_prov = prov_a.clone();
                    for (fk, _) in &other.faces {
                        let v_keys = other.face_vertices(fk);
                        let mut new_vks = Vec::with_capacity(v_keys.len());
                        for vk in v_keys {
                            let v = &other.vertices[vk];
                            new_vks.push(res.add_vertex_with_uv(v.position, v.uv));
                        }
                        new_vks.reverse(); // Invert normal for internal cavity
                        if let Ok(new_fk) = res.add_face(&new_vks) {
                            if let Some(&pid) = prov_b.face_to_id.get(&fk) {
                                out_prov.face_to_id.insert(new_fk, pid);
                            }
                        }
                    }
                    res.update_normals();
                    return Ok((res, out_prov));
                }
                BooleanOp::Intersection => return Ok((other.clone(), prov_b.clone())),
            }
        }

        let a_polys = self.to_bsp_polygons_with_provenance(prov_a);
        let b_polys = other.to_bsp_polygons_with_provenance(prov_b);

        let mut a = BspNode::from_polygons(a_polys);
        let mut b = BspNode::from_polygons(b_polys);

        let mut result_polygons = Vec::new();

        match op {
            BooleanOp::Union => {
                a.clip_to(&b);
                b.clip_to(&a);
                b.invert();
                b.clip_to(&a);
                b.invert();
                let mut b_all = Vec::new();
                b.all_polygons(&mut b_all);
                a.build(b_all);
                a.all_polygons(&mut result_polygons);
            }
            BooleanOp::Difference => {
                a.invert();
                a.clip_to(&b);
                b.clip_to(&a);
                b.invert();
                b.clip_to(&a);
                b.invert();
                let mut b_all = Vec::new();
                b.all_polygons(&mut b_all);
                a.build(b_all);
                a.invert();
                a.all_polygons(&mut result_polygons);
            }
            BooleanOp::Intersection => {
                a.invert();
                b.clip_to(&a);
                b.invert();
                a.clip_to(&b);
                b.clip_to(&a);
                let mut b_all = Vec::new();
                b.all_polygons(&mut b_all);
                a.build(b_all);
                a.invert();
                a.all_polygons(&mut result_polygons);
            }
        }

        let (mut mesh, mut out_prov) = Self::from_bsp_polygons_with_provenance(&result_polygons)?;
        if mesh.faces.is_empty() && (op == BooleanOp::Union || op == BooleanOp::Difference) {
            return Ok((self.clone(), prov_a.clone()));
        }
        out_prov.face_to_id.retain(|fk, _| mesh.faces.contains_key(*fk));
        mesh.update_normals();
        Ok((mesh, out_prov))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::tnp::TnpLookupOutcome;

    #[test]
    fn test_boolean_with_provenance_when_difference_should_preserve_face_lineage() {
        let a = Primitives::create_cube(2.0);
        let mut b = Primitives::create_cube(1.0);
        for v in b.vertices.values_mut() {
            v.position += Vec3::new(0.8, 0.0, 0.0);
        }
        let prov_a = ProvenanceTable::seed_from_mesh(&a, 100);
        let prov_b = ProvenanceTable::seed_from_mesh(&b, 200);

        let (res, out_prov) = a
            .boolean_with_provenance(&b, BooleanOp::Difference, &prov_a, &prov_b)
            .expect("boolean");
        assert!(!res.faces.is_empty());
        assert!(!out_prov.face_to_id.is_empty());

        let resolved_or_ambiguous = prov_a
            .face_to_id
            .values()
            .filter(|&&pid| {
                matches!(
                    out_prov.resolve_face(pid),
                    TnpLookupOutcome::Resolved(_) | TnpLookupOutcome::Ambiguous(_)
                )
            })
            .count();
        assert!(resolved_or_ambiguous > 0);
    }
}
