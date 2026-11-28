//! CNC Toolpath Generation, Coordinate Motion Planning & Machining Physics.
//!
//! Generates G00 rapid, G01 linear feed, G02/G03 arc, and canned cycle toolpaths
//! for facing, 2.5D adaptive clearing, 3D ball-end surfacing, and peck drilling.

use core_math::{Mat4, Ray, Vec2, Vec3};
use crate::mesh::Mesh;
use super::operation::{CamOperationType, CamOpSettings};
use super::tool::CncTool;

/// CNC motion type indicating interpolation mode and speed category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CncMotionType {
    /// Non-cutting rapid traverse motion (G00).
    Rapid,
    /// Linear cutting feed motion (G01).
    Linear,
    /// Clockwise circular cutting arc interpolation (G02).
    ArcCw,
    /// Counter-clockwise circular cutting arc interpolation (G03).
    ArcCcw,
    /// Controlled vertical downward plunge motion (G01 at plunge feed rate).
    Plunge,
    /// Fast upward retraction to safe clearance plane (G00).
    Retract,
    /// Dwell at coordinate (G04).
    Dwell,
}

/// A single 3D coordinate point in a CNC toolpath.
#[derive(Debug, Clone, PartialEq)]
pub struct CncToolpathPoint {
    /// Absolute position (X, Y, Z) in workpiece coordinate system (WCS).
    pub position: Vec3,
    /// Motion interpolation type.
    pub motion: CncMotionType,
    /// Programmed feed rate in millimeters per minute (mm/min).
    pub feed_rate: f32,
    /// Optional incremental circular arc center offset (I, J relative to start).
    pub arc_center_offset: Option<Vec2>,
}

impl CncToolpathPoint {
    /// Creates a rapid traverse point (G00).
    pub fn rapid(pos: Vec3, rapid_feed: f32) -> Self {
        Self {
            position: pos,
            motion: CncMotionType::Rapid,
            feed_rate: rapid_feed,
            arc_center_offset: None,
        }
    }

    /// Creates a linear cutting feed point (G01).
    pub fn linear(pos: Vec3, feed: f32) -> Self {
        Self {
            position: pos,
            motion: CncMotionType::Linear,
            feed_rate: feed,
            arc_center_offset: None,
        }
    }

    /// Creates a plunge feed point (G01 at plunge feed).
    pub fn plunge(pos: Vec3, plunge_feed: f32) -> Self {
        Self {
            position: pos,
            motion: CncMotionType::Plunge,
            feed_rate: plunge_feed,
            arc_center_offset: None,
        }
    }

    /// Creates a retract motion point (G00 to clearance).
    pub fn retract(pos: Vec3, rapid_feed: f32) -> Self {
        Self {
            position: pos,
            motion: CncMotionType::Retract,
            feed_rate: rapid_feed,
            arc_center_offset: None,
        }
    }
}

/// Complete CNC Toolpath containing an ordered sequence of tool motions and machining statistics.
#[derive(Debug, Clone, PartialEq)]
pub struct CncToolpath {
    /// Ordered sequence of coordinate motion points.
    pub points: Vec<CncToolpathPoint>,
    /// Tool used for this operation.
    pub tool: CncTool,
    /// Type of machining operation executed.
    pub op_type: CamOperationType,
    /// Total cutting distance traveled in millimeters (G01, G02, G03).
    pub total_cutting_distance_mm: f32,
    /// Total non-cutting rapid distance traveled in millimeters (G00).
    pub total_rapid_distance_mm: f32,
    /// Estimated time spent actively cutting material in seconds.
    pub estimated_cutting_time_secs: f32,
    /// Estimated time spent in rapid positioning in seconds.
    pub estimated_rapid_time_secs: f32,
}

impl CncToolpath {
    /// Creates an empty toolpath for a specific tool and operation.
    pub fn new(tool: CncTool, op_type: CamOperationType) -> Self {
        Self {
            points: Vec::new(),
            tool,
            op_type,
            total_cutting_distance_mm: 0.0,
            total_rapid_distance_mm: 0.0,
            estimated_cutting_time_secs: 0.0,
            estimated_rapid_time_secs: 0.0,
        }
    }

    /// Total cycle time in seconds.
    pub fn total_time_secs(&self) -> f32 {
        self.estimated_cutting_time_secs + self.estimated_rapid_time_secs
    }

    /// Total distance traveled in millimeters.
    pub fn total_distance_mm(&self) -> f32 {
        self.total_cutting_distance_mm + self.total_rapid_distance_mm
    }

    /// Appends a point to the toolpath.
    pub fn push(&mut self, point: CncToolpathPoint) {
        self.points.push(point);
    }

    /// Recalculates total distances and cycle times based on motion points.
    pub fn recalculate_stats(&mut self) {
        self.total_cutting_distance_mm = 0.0;
        self.total_rapid_distance_mm = 0.0;
        self.estimated_cutting_time_secs = 0.0;
        self.estimated_rapid_time_secs = 0.0;

        if self.points.len() < 2 {
            return;
        }

        for i in 1..self.points.len() {
            let prev = self.points[i - 1].position;
            let curr = self.points[i].position;
            let dist = (curr - prev).length();
            let motion = self.points[i].motion;
            let feed = self.points[i].feed_rate.max(1.0); // mm/min

            match motion {
                CncMotionType::Rapid | CncMotionType::Retract => {
                    self.total_rapid_distance_mm += dist;
                    self.estimated_rapid_time_secs += (dist / feed) * 60.0;
                }
                _ => {
                    self.total_cutting_distance_mm += dist;
                    self.estimated_cutting_time_secs += (dist / feed) * 60.0;
                }
            }
        }
    }
}

/// Generates a planar Facing toolpath across a stock rectangular footprint down to target Z.
pub fn generate_facing_toolpath(
    stock_min: Vec3,
    stock_max: Vec3,
    target_z: f32,
    tool: &CncTool,
    settings: &CamOpSettings,
) -> CncToolpath {
    let mut tp = CncToolpath::new(tool.clone(), CamOperationType::Facing);
    let cut_feed = settings.cutting_feed.unwrap_or(tool.cutting_feed);
    let plunge_feed = settings.plunge_feed.unwrap_or(tool.plunge_feed);
    let rapid_feed = tool.rapid_feed;

    let margin = tool.radius() + 2.0;
    let min_x = stock_min.x - margin;
    let max_x = stock_max.x + margin;
    let min_y = stock_min.y - tool.radius();
    let max_y = stock_max.y + tool.radius();

    let stepover = settings.stepover.clamp(0.5, tool.diameter * 0.95);
    let stepdown = settings.stepdown.max(0.1);

    // Initial rapid to clearance plane
    tp.push(CncToolpathPoint::rapid(
        Vec3::new(min_x, min_y, settings.clearance_z),
        rapid_feed,
    ));

    let mut current_z = settings.stock_top_z;
    while current_z > target_z {
        current_z = (current_z - stepdown).max(target_z);

        let mut y = min_y;
        let mut forward = true;

        while y <= max_y + 1e-4 {
            let start_x = if forward { min_x } else { max_x };
            let end_x = if forward { max_x } else { min_x };

            // Rapid to start of pass at retract height
            tp.push(CncToolpathPoint::rapid(
                Vec3::new(start_x, y, settings.retract_z),
                rapid_feed,
            ));
            // Plunge to cutting depth
            tp.push(CncToolpathPoint::plunge(
                Vec3::new(start_x, y, current_z),
                plunge_feed,
            ));
            // Linear cutting pass
            tp.push(CncToolpathPoint::linear(
                Vec3::new(end_x, y, current_z),
                cut_feed,
            ));

            if settings.zigzag {
                y += stepover;
                forward = !forward;
                if y <= max_y + 1e-4 {
                    // Connect next pass at cut depth
                    let next_start_x = if forward { min_x } else { max_x };
                    tp.push(CncToolpathPoint::linear(
                        Vec3::new(next_start_x, y, current_z),
                        cut_feed,
                    ));
                }
            } else {
                // One-way: retract to safe clearance between passes
                tp.push(CncToolpathPoint::retract(
                    Vec3::new(end_x, y, settings.retract_z),
                    rapid_feed,
                ));
                y += stepover;
            }
        }
    }

    // Final retract to clearance
    if let Some(last) = tp.points.last().cloned() {
        tp.push(CncToolpathPoint::retract(
            Vec3::new(last.position.x, last.position.y, settings.clearance_z),
            rapid_feed,
        ));
    }

    tp.recalculate_stats();
    tp
}

/// Generates a 2.5D Adaptive Clearing roughing toolpath slicing down layer-by-layer.
pub fn generate_adaptive_roughing_toolpath(
    mesh: &Mesh,
    stock_min: Vec3,
    stock_max: Vec3,
    tool: &CncTool,
    settings: &CamOpSettings,
) -> CncToolpath {
    let mut tp = CncToolpath::new(tool.clone(), CamOperationType::AdaptiveRoughing);
    let cut_feed = settings.cutting_feed.unwrap_or(tool.cutting_feed);
    let plunge_feed = settings.plunge_feed.unwrap_or(tool.plunge_feed);
    let rapid_feed = tool.rapid_feed;

    let part_aabb = mesh.compute_aabb();
    let clearance_margin = tool.radius() + settings.stock_to_leave;
    let stepover = settings.stepover.clamp(0.5, tool.diameter * 0.8);
    let stepdown = settings.stepdown.max(0.2);

    tp.push(CncToolpathPoint::rapid(
        Vec3::new(stock_min.x, stock_min.y, settings.clearance_z),
        rapid_feed,
    ));

    let mut current_z = settings.stock_top_z;
    while current_z > settings.stock_bottom_z {
        current_z = (current_z - stepdown).max(settings.stock_bottom_z);

        // Raster clearing passes around part bounds
        let mut y = stock_min.y;
        let mut forward = true;

        while y <= stock_max.y + 1e-4 {
            // Check if this Y pass intersects the part obstacle
            let part_in_y = y >= (part_aabb.min.y - clearance_margin)
                && y <= (part_aabb.max.y + clearance_margin)
                && current_z >= part_aabb.min.z;

            if part_in_y {
                // Clear left stock region outside the part
                let left_end_x = (part_aabb.min.x - clearance_margin).max(stock_min.x);
                if left_end_x > stock_min.x {
                    tp.push(CncToolpathPoint::rapid(
                        Vec3::new(stock_min.x, y, settings.retract_z),
                        rapid_feed,
                    ));
                    tp.push(CncToolpathPoint::plunge(
                        Vec3::new(stock_min.x, y, current_z),
                        plunge_feed,
                    ));
                    tp.push(CncToolpathPoint::linear(
                        Vec3::new(left_end_x, y, current_z),
                        cut_feed,
                    ));
                    tp.push(CncToolpathPoint::retract(
                        Vec3::new(left_end_x, y, settings.retract_z),
                        rapid_feed,
                    ));
                }

                // Clear right stock region outside the part
                let right_start_x = (part_aabb.max.x + clearance_margin).min(stock_max.x);
                if right_start_x < stock_max.x {
                    tp.push(CncToolpathPoint::rapid(
                        Vec3::new(right_start_x, y, settings.retract_z),
                        rapid_feed,
                    ));
                    tp.push(CncToolpathPoint::plunge(
                        Vec3::new(right_start_x, y, current_z),
                        plunge_feed,
                    ));
                    tp.push(CncToolpathPoint::linear(
                        Vec3::new(stock_max.x, y, current_z),
                        cut_feed,
                    ));
                    tp.push(CncToolpathPoint::retract(
                        Vec3::new(stock_max.x, y, settings.retract_z),
                        rapid_feed,
                    ));
                }
            } else {
                // Clear full width
                let start_x = if forward { stock_min.x } else { stock_max.x };
                let end_x = if forward { stock_max.x } else { stock_min.x };

                tp.push(CncToolpathPoint::rapid(
                    Vec3::new(start_x, y, settings.retract_z),
                    rapid_feed,
                ));
                tp.push(CncToolpathPoint::plunge(
                    Vec3::new(start_x, y, current_z),
                    plunge_feed,
                ));
                tp.push(CncToolpathPoint::linear(
                    Vec3::new(end_x, y, current_z),
                    cut_feed,
                ));
                tp.push(CncToolpathPoint::retract(
                    Vec3::new(end_x, y, settings.retract_z),
                    rapid_feed,
                ));
                forward = !forward;
            }

            y += stepover;
        }
    }

    if let Some(last) = tp.points.last().cloned() {
        tp.push(CncToolpathPoint::retract(
            Vec3::new(last.position.x, last.position.y, settings.clearance_z),
            rapid_feed,
        ));
    }

    tp.recalculate_stats();
    tp
}

/// Generates a 3D Contoured Surfacing raster toolpath with ball end mill height tracing.
pub fn generate_3d_surfacing_toolpath(
    mesh: &Mesh,
    tool: &CncTool,
    settings: &CamOpSettings,
) -> CncToolpath {
    let mut tp = CncToolpath::new(tool.clone(), CamOperationType::Parallel3DSurfacing);
    let cut_feed = settings.cutting_feed.unwrap_or(tool.cutting_feed);
    let plunge_feed = settings.plunge_feed.unwrap_or(tool.plunge_feed);
    let rapid_feed = tool.rapid_feed;

    let aabb = mesh.compute_aabb();
    let stepover = settings.stepover.clamp(0.1, tool.diameter * 0.5);
    let sample_res_x = (tool.radius() * 0.5).clamp(0.2, 2.0);

    tp.push(CncToolpathPoint::rapid(
        Vec3::new(aabb.min.x, aabb.min.y, settings.clearance_z),
        rapid_feed,
    ));

    let mut y = aabb.min.y;
    let mut forward = true;
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let model_matrix = Mat4::IDENTITY;

    while y <= aabb.max.y + 1e-4 {
        let x_start = if forward { aabb.min.x } else { aabb.max.x };
        let x_end = if forward { aabb.max.x } else { aabb.min.x };
        let x_step = if forward { sample_res_x } else { -sample_res_x };

        let mut pass_points = Vec::new();
        let mut x = x_start;

        while (forward && x <= x_end + 1e-4) || (!forward && x >= x_end - 1e-4) {
            let ray_origin = Vec3::new(x, y, aabb.max.z + 10.0);
            let ray = Ray::new(ray_origin, ray_dir);
            let hit_z = if let Some(hit) = mesh.raycast(&ray, &model_matrix) {
                hit.point.z
            } else {
                aabb.min.z
            };

            // Offset tool tip: for ball end mill, tip sits directly on surface
            let tip_z = hit_z;
            pass_points.push(Vec3::new(x, y, tip_z));
            x += x_step;
        }

        if let Some(first) = pass_points.first() {
            // Rapid to start of pass at retract height
            tp.push(CncToolpathPoint::rapid(
                Vec3::new(first.x, first.y, settings.retract_z),
                rapid_feed,
            ));
            // Plunge down to surface
            tp.push(CncToolpathPoint::plunge(*first, plunge_feed));

            // Trace along sampled surface points
            for pt in pass_points.iter().skip(1) {
                tp.push(CncToolpathPoint::linear(*pt, cut_feed));
            }

            // Retract if not zigzag or at end of pass
            if !settings.zigzag {
                if let Some(last) = pass_points.last() {
                    tp.push(CncToolpathPoint::retract(
                        Vec3::new(last.x, last.y, settings.retract_z),
                        rapid_feed,
                    ));
                }
            }
        }

        y += stepover;
        forward = !forward;
    }

    if let Some(last) = tp.points.last().cloned() {
        tp.push(CncToolpathPoint::retract(
            Vec3::new(last.position.x, last.position.y, settings.clearance_z),
            rapid_feed,
        ));
    }

    tp.recalculate_stats();
    tp
}

/// Generates a Peck Drilling canned cycle toolpath for a list of hole centers.
pub fn generate_drilling_toolpath(
    hole_centers: &[Vec3],
    depth: f32,
    tool: &CncTool,
    settings: &CamOpSettings,
) -> CncToolpath {
    let mut tp = CncToolpath::new(tool.clone(), CamOperationType::PeckDrilling);
    let plunge_feed = settings.plunge_feed.unwrap_or(tool.plunge_feed);
    let rapid_feed = tool.rapid_feed;
    let peck_depth = settings.peck_depth.max(0.5);

    if hole_centers.is_empty() {
        return tp;
    }

    tp.push(CncToolpathPoint::rapid(
        Vec3::new(hole_centers[0].x, hole_centers[0].y, settings.clearance_z),
        rapid_feed,
    ));

    for hole in hole_centers {
        let hole_x = hole.x;
        let hole_y = hole.y;
        let top_z = hole.z;
        let target_z = top_z - depth.abs();
        let retract_z = top_z + 2.0;

        // Rapid to hole location at clearance height
        tp.push(CncToolpathPoint::rapid(
            Vec3::new(hole_x, hole_y, settings.clearance_z),
            rapid_feed,
        ));
        // Rapid down to retract plane above hole
        tp.push(CncToolpathPoint::rapid(
            Vec3::new(hole_x, hole_y, retract_z),
            rapid_feed,
        ));

        // Peck drilling cycle
        let mut curr_z = top_z;
        while curr_z > target_z {
            curr_z = (curr_z - peck_depth).max(target_z);

            // Plunge down peck increment
            tp.push(CncToolpathPoint::plunge(
                Vec3::new(hole_x, hole_y, curr_z),
                plunge_feed,
            ));
            // Retract for chip clearing
            tp.push(CncToolpathPoint::retract(
                Vec3::new(hole_x, hole_y, retract_z),
                rapid_feed,
            ));
            // Rapid back down to just above cut floor (0.5mm clearance)
            if curr_z > target_z {
                tp.push(CncToolpathPoint::rapid(
                    Vec3::new(hole_x, hole_y, curr_z + 0.5),
                    rapid_feed,
                ));
            }
        }

        // Retract to clearance plane before next hole
        tp.push(CncToolpathPoint::retract(
            Vec3::new(hole_x, hole_y, settings.clearance_z),
            rapid_feed,
        ));
    }

    tp.recalculate_stats();
    tp
}
