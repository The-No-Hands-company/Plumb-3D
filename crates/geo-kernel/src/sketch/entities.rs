//! 2D CAD Sketch Entities (Points, Segments, Circles, Arcs, and Profiles).

use super::constraints::SketchConstraint;
use super::workplane::Workplane;
use core_math::{vec2, Vec2};
use serde::{Deserialize, Serialize};

/// Type-safe identifier for points in a sketch.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SketchPointId(pub usize);

/// Type-safe identifier for geometric entities in a sketch.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SketchEntityId(pub usize);

/// A 2D point on a sketch workplane.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SketchPoint {
    pub id: SketchPointId,
    pub pos: Vec2,
    /// Locked to absolute coordinates (cannot be moved by constraints).
    pub is_fixed: bool,
    /// Auxiliary construction geometry (not exported to solid faces).
    pub is_construction: bool,
}

impl SketchPoint {
    pub fn new(id: SketchPointId, pos: Vec2) -> Self {
        Self {
            id,
            pos,
            is_fixed: false,
            is_construction: false,
        }
    }

    pub fn fixed(id: SketchPointId, pos: Vec2) -> Self {
        Self {
            id,
            pos,
            is_fixed: true,
            is_construction: false,
        }
    }
}

/// 2D straight line segment between two points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SketchLine {
    pub start: SketchPointId,
    pub end: SketchPointId,
    pub is_construction: bool,
}

/// 2D circular arc defined by a center point, start point, and end point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SketchArc {
    pub center: SketchPointId,
    pub start: SketchPointId,
    pub end: SketchPointId,
    pub radius: f32,
    pub ccw: bool,
    pub is_construction: bool,
}

/// 2D full circle defined by center point and radius.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SketchCircle {
    pub center: SketchPointId,
    pub radius: f32,
    pub is_construction: bool,
}

/// Geometric entity on a 2D sketch plane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SketchEntity {
    Line(SketchLine),
    Arc(SketchArc),
    Circle(SketchCircle),
}

impl SketchEntity {
    pub fn is_construction(&self) -> bool {
        match self {
            Self::Line(l) => l.is_construction,
            Self::Arc(a) => a.is_construction,
            Self::Circle(c) => c.is_construction,
        }
    }
}

/// Complete 2D parametric CAD sketch hosted on a 3D workplane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sketch {
    pub name: String,
    pub workplane: Workplane,
    pub points: Vec<SketchPoint>,
    pub entities: Vec<SketchEntity>,
    pub constraints: Vec<SketchConstraint>,
    next_point_id: usize,
    next_entity_id: usize,
}

impl Default for Sketch {
    fn default() -> Self {
        Self::new("Sketch_1", Workplane::xy())
    }
}

impl Sketch {
    pub fn new(name: impl Into<String>, workplane: Workplane) -> Self {
        Self {
            name: name.into(),
            workplane,
            points: Vec::new(),
            entities: Vec::new(),
            constraints: Vec::new(),
            next_point_id: 0,
            next_entity_id: 0,
        }
    }

    /// Adds a new point to the sketch and returns its ID.
    pub fn add_point(&mut self, pos: Vec2) -> SketchPointId {
        let id = SketchPointId(self.next_point_id);
        self.next_point_id += 1;
        self.points.push(SketchPoint::new(id, pos));
        id
    }

    /// Adds a fixed anchor point to the sketch.
    pub fn add_fixed_point(&mut self, pos: Vec2) -> SketchPointId {
        let id = SketchPointId(self.next_point_id);
        self.next_point_id += 1;
        self.points.push(SketchPoint::fixed(id, pos));
        id
    }

    /// Retrieves point by ID.
    #[must_use]
    pub fn get_point(&self, id: SketchPointId) -> Option<&SketchPoint> {
        self.points.iter().find(|p| p.id == id)
    }

    /// Retrieves mutable point by ID.
    #[must_use]
    pub fn get_point_mut(&mut self, id: SketchPointId) -> Option<&mut SketchPoint> {
        self.points.iter_mut().find(|p| p.id == id)
    }

    /// Adds a line segment between two existing points.
    pub fn add_line(&mut self, start: SketchPointId, end: SketchPointId) -> SketchEntityId {
        let id = SketchEntityId(self.next_entity_id);
        self.next_entity_id += 1;
        self.entities.push(SketchEntity::Line(SketchLine {
            start,
            end,
            is_construction: false,
        }));
        id
    }

    /// Adds a circle with a center point and numeric radius.
    pub fn add_circle(&mut self, center: SketchPointId, radius: f32) -> SketchEntityId {
        let id = SketchEntityId(self.next_entity_id);
        self.next_entity_id += 1;
        self.entities.push(SketchEntity::Circle(SketchCircle {
            center,
            radius: radius.abs(),
            is_construction: false,
        }));
        id
    }

    /// Adds a 3-point circular arc.
    pub fn add_arc(
        &mut self,
        center: SketchPointId,
        start: SketchPointId,
        end: SketchPointId,
        radius: f32,
        ccw: bool,
    ) -> SketchEntityId {
        let id = SketchEntityId(self.next_entity_id);
        self.next_entity_id += 1;
        self.entities.push(SketchEntity::Arc(SketchArc {
            center,
            start,
            end,
            radius: radius.abs(),
            ccw,
            is_construction: false,
        }));
        id
    }

    /// Convenience helper to create a 2-corner rectangle (adds 4 points and 4 lines).
    pub fn add_rectangle(&mut self, p_min: Vec2, p_max: Vec2) -> [SketchEntityId; 4] {
        let p0 = self.add_point(vec2(p_min.x, p_min.y));
        let p1 = self.add_point(vec2(p_max.x, p_min.y));
        let p2 = self.add_point(vec2(p_max.x, p_max.y));
        let p3 = self.add_point(vec2(p_min.x, p_max.y));

        let l0 = self.add_line(p0, p1);
        let l1 = self.add_line(p1, p2);
        let l2 = self.add_line(p2, p3);
        let l3 = self.add_line(p3, p0);

        [l0, l1, l2, l3]
    }

    /// Computes the 2D bounding box of all sketch points.
    pub fn bounding_box(&self) -> (Vec2, Vec2) {
        if self.points.is_empty() {
            return (Vec2::ZERO, Vec2::ZERO);
        }
        let mut min = self.points[0].pos;
        let mut max = self.points[0].pos;
        for p in &self.points[1..] {
            min = min.min(p.pos);
            max = max.max(p.pos);
        }
        (min, max)
    }

    fn collect_non_construction_lines(&self) -> Vec<(Vec2, Vec2)> {
        self.entities
            .iter()
            .filter_map(|e| match e {
                SketchEntity::Line(l) if !l.is_construction => {
                    let a = self.get_point(l.start)?.pos;
                    let b = self.get_point(l.end)?.pos;
                    Some((a, b))
                }
                _ => None,
            })
            .collect()
    }

    fn collect_non_construction_circles(&self) -> Vec<(Vec2, f32)> {
        self.entities
            .iter()
            .filter_map(|e| match e {
                SketchEntity::Circle(c) if !c.is_construction => {
                    let center = self.get_point(c.center)?.pos;
                    Some((center, c.radius))
                }
                _ => None,
            })
            .collect()
    }

    fn replicate_lines<F: Fn(Vec2) -> Vec2>(&mut self, map_pt: F) -> usize {
        let lines = self.collect_non_construction_lines();
        let count = lines.len();
        for (a, b) in lines {
            let pa = self.add_point(map_pt(a));
            let pb = self.add_point(map_pt(b));
            self.add_line(pa, pb);
        }
        count
    }

    fn replicate_circles<F: Fn(Vec2) -> Vec2>(&mut self, map_pt: F) -> usize {
        let circles = self.collect_non_construction_circles();
        let count = circles.len();
        for (center, radius) in circles {
            let c_id = self.add_point(map_pt(center));
            let id = SketchEntityId(self.next_entity_id);
            self.next_entity_id += 1;
            self.entities.push(SketchEntity::Circle(SketchCircle {
                center: c_id,
                radius,
                is_construction: false,
            }));
            let _ = id;
        }
        count
    }

    /// Mirrors all non-construction sketch lines and circles across the local X = 0 axis.
    pub fn mirror_x(&mut self) -> usize {
        self.replicate_lines(|p| vec2(-p.x, p.y)) + self.replicate_circles(|p| vec2(-p.x, p.y))
    }

    /// Creates `copies` linear pattern instances stepped by `step`.
    pub fn linear_pattern(&mut self, copies: usize, step: Vec2) -> usize {
        if !step.is_finite() || step.length_squared() <= 1e-10 {
            return 0;
        }
        let base_lines = self.collect_non_construction_lines();
        let base_circles = self.collect_non_construction_circles();
        let mut added = 0;
        for i in 1..copies.max(1) {
            let off = step * i as f32;
            for &(a, b) in &base_lines {
                let pa = self.add_point(a + off);
                let pb = self.add_point(b + off);
                self.add_line(pa, pb);
                added += 1;
            }
            for &(center, radius) in &base_circles {
                let c_id = self.add_point(center + off);
                self.next_entity_id += 1;
                self.entities.push(SketchEntity::Circle(SketchCircle {
                    center: c_id,
                    radius,
                    is_construction: false,
                }));
                added += 1;
            }
        }
        added
    }

    /// Creates `count` circular pattern instances rotated evenly around `center`.
    pub fn circular_pattern(&mut self, count: usize, center: Vec2) -> usize {
        if !center.is_finite() {
            return 0;
        }
        let base_lines = self.collect_non_construction_lines();
        let base_circles = self.collect_non_construction_circles();
        let mut added = 0;
        let total = count.max(2);
        for i in 1..total {
            let ang = (i as f32 / total as f32) * std::f32::consts::TAU;
            let (s, c) = ang.sin_cos();
            let rot = |p: Vec2| {
                let r = p - center;
                center + vec2(r.x * c - r.y * s, r.x * s + r.y * c)
            };
            for &(a, b) in &base_lines {
                let pa = self.add_point(rot(a));
                let pb = self.add_point(rot(b));
                self.add_line(pa, pb);
                added += 1;
            }
            for &(cc, radius) in &base_circles {
                let c_id = self.add_point(rot(cc));
                self.next_entity_id += 1;
                self.entities.push(SketchEntity::Circle(SketchCircle {
                    center: c_id,
                    radius,
                    is_construction: false,
                }));
                added += 1;
            }
        }
        added
    }

    /// Offsets existing line endpoints outward/inward around the sketch center.
    pub fn offset_profile(&mut self, offset_dist: f32) -> usize {
        if !offset_dist.is_finite() || offset_dist.abs() <= 1e-6 {
            return 0;
        }
        let (mn, mx) = self.bounding_box();
        let center = (mn + mx) * 0.5;
        self.replicate_lines(|p| {
            let d = (p - center).normalize_or_zero();
            p + d * offset_dist
        })
    }

    /// Bevels/fillets sharp line corners by trimming each segment by `radius` and bridging shared corners.
    pub fn fillet_corners(&mut self, radius: f32) -> usize {
        if !radius.is_finite() || radius <= 0.0 {
            return 0;
        }
        let r = radius.max(0.01);
        let mut trimmed_segs = Vec::new();
        for (idx, e) in self.entities.iter().enumerate() {
            if let SketchEntity::Line(l) = e {
                if !l.is_construction {
                    if let (Some(pa), Some(pb)) = (self.get_point(l.start), self.get_point(l.end)) {
                        let dir = pb.pos - pa.pos;
                        let len = dir.length();
                        if len > r * 2.2 {
                            let u = dir / len;
                            trimmed_segs.push((idx, l.start, pa.pos + u * r, l.end, pb.pos - u * r));
                        }
                    }
                }
            }
        }
        let count = trimmed_segs.len();
        let mut corner_endpoints: std::collections::HashMap<SketchPointId, Vec<SketchPointId>> =
            std::collections::HashMap::new();
        for (idx, sa, p_a, sb, p_b) in trimmed_segs {
            let new_a = self.add_point(p_a);
            let new_b = self.add_point(p_b);
            if let Some(SketchEntity::Line(l)) = self.entities.get_mut(idx) {
                l.start = new_a;
                l.end = new_b;
            }
            corner_endpoints.entry(sa).or_default().push(new_a);
            corner_endpoints.entry(sb).or_default().push(new_b);
        }
        for (_, pts) in corner_endpoints {
            if pts.len() == 2 {
                self.add_line(pts[0], pts[1]);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sketch_entities_creation() {
        let mut sketch = Sketch::new("BaseSketch", Workplane::xy());
        let p1 = sketch.add_point(vec2(0.0, 0.0));
        let p2 = sketch.add_point(vec2(10.0, 0.0));
        let line_id = sketch.add_line(p1, p2);

        assert_eq!(sketch.points.len(), 2);
        assert_eq!(sketch.entities.len(), 1);
        assert_eq!(line_id, SketchEntityId(0));

        let rect_lines = sketch.add_rectangle(vec2(0.0, 0.0), vec2(50.0, 30.0));
        assert_eq!(rect_lines.len(), 4);
        assert_eq!(sketch.points.len(), 6);
        assert!(sketch.offset_profile(2.0) > 0);
        assert!(sketch.fillet_corners(1.0) > 0);
        assert!(sketch.mirror_x() > 0);
        assert!(sketch.linear_pattern(2, vec2(60.0, 0.0)) > 0);
        assert!(sketch.circular_pattern(3, Vec2::ZERO) > 0);
    }

    #[test]
    fn test_sketch_fillet_preserves_closed_loop_and_circle_patterns() {
        let mut rect = Sketch::new("FilletRect", Workplane::xy());
        rect.add_rectangle(vec2(0.0, 0.0), vec2(10.0, 10.0));
        assert_eq!(rect.fillet_corners(1.0), 4);
        assert_eq!(rect.offset_profile(0.0), 0);
        assert_eq!(rect.linear_pattern(2, Vec2::ZERO), 0);
        let mesh = crate::sketch::mesh_gen::extrude_sketch(&rect, 2.0)
            .expect("Filleted rectangle remains a closed extrudable loop");
        assert_eq!(mesh.face_count(), 10);

        let mut holes = Sketch::new("BoltHoles", Workplane::xy());
        let c = holes.add_point(vec2(5.0, 0.0));
        holes.entities.push(SketchEntity::Circle(SketchCircle {
            center: c,
            radius: 1.0,
            is_construction: false,
        }));
        assert_eq!(holes.circular_pattern(4, Vec2::ZERO), 3);
        assert_eq!(holes.mirror_x(), 4);
    }
}
