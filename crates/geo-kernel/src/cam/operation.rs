//! CAM Operation Types, Machining Strategies, and Parameter Settings.
//!
//! Configures 2.5D facing, adaptive volume roughing, 3D ball-end surfacing,
//! and peck drilling canned cycles.

/// Types of CNC machining operations supported by the CAM subsystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CamOperationType {
    /// High-efficiency top face flattening (zigzag or one-way raster).
    Facing,
    /// 2.5D axial multi-level clearing removing raw stock around or inside parts.
    AdaptiveRoughing,
    /// 3D parallel raster finishing following 3D mesh contours with ball mill.
    Parallel3DSurfacing,
    /// Deep hole peck drilling cycle with chip-breaking retractions.
    PeckDrilling,
}

/// Machining strategy and parameter settings for a CAM operation.
#[derive(Debug, Clone, PartialEq)]
pub struct CamOpSettings {
    /// Machining operation type.
    pub op_type: CamOperationType,
    /// Radial stepover between adjacent tool passes in millimeters ($a_e$).
    pub stepover: f32,
    /// Axial depth of cut per Z-level pass in millimeters ($a_p$).
    pub stepdown: f32,
    /// Material allowance to leave for finishing passes in millimeters.
    pub stock_to_leave: f32,
    /// Absolute clearance height for safe rapid traverse in millimeters ($Z_{clear}$).
    pub clearance_z: f32,
    /// Absolute retract height for quick repositioning between cuts in millimeters ($Z_{retract}$).
    pub retract_z: f32,
    /// Top surface coordinate of raw stock block in millimeters ($Z_{top}$).
    pub stock_top_z: f32,
    /// Final floor target depth of cut in millimeters ($Z_{bottom}$).
    pub stock_bottom_z: f32,
    /// True for climb milling (preferred for tool life/finish), false for conventional milling.
    pub climb_milling: bool,
    /// True for bidirectional zigzag passes; false for unidirectional passes with rapid return.
    pub zigzag: bool,
    /// Depth increment per peck for canned drilling cycles in millimeters.
    pub peck_depth: f32,
    /// Optional spindle speed override in RPM (defaults to tool RPM if None).
    pub spindle_rpm: Option<f32>,
    /// Optional cutting feed rate override in mm/min (defaults to tool feed if None).
    pub cutting_feed: Option<f32>,
    /// Optional plunge feed rate override in mm/min.
    pub plunge_feed: Option<f32>,
}

impl CamOpSettings {
    /// Default setup for a Facing operation.
    pub fn facing(stock_top_z: f32, target_z: f32, tool_diameter: f32) -> Self {
        let stepover = (tool_diameter * 0.65).max(0.5);
        Self {
            op_type: CamOperationType::Facing,
            stepover,
            stepdown: 1.5,
            stock_to_leave: 0.0,
            clearance_z: stock_top_z + 10.0,
            retract_z: stock_top_z + 2.0,
            stock_top_z,
            stock_bottom_z: target_z,
            climb_milling: true,
            zigzag: true,
            peck_depth: 2.0,
            spindle_rpm: None,
            cutting_feed: None,
            plunge_feed: None,
        }
    }

    /// Default setup for an Adaptive Roughing operation.
    pub fn adaptive_roughing(
        stock_top_z: f32,
        stock_bottom_z: f32,
        tool_diameter: f32,
    ) -> Self {
        let stepover = (tool_diameter * 0.45).max(0.5);
        Self {
            op_type: CamOperationType::AdaptiveRoughing,
            stepover,
            stepdown: (tool_diameter * 0.75).max(1.0),
            stock_to_leave: 0.5,
            clearance_z: stock_top_z + 10.0,
            retract_z: stock_top_z + 2.0,
            stock_top_z,
            stock_bottom_z,
            climb_milling: true,
            zigzag: false,
            peck_depth: 2.0,
            spindle_rpm: None,
            cutting_feed: None,
            plunge_feed: None,
        }
    }

    /// Default setup for a 3D Contoured Surfacing operation.
    pub fn surfacing_3d(stock_top_z: f32, stock_bottom_z: f32, tool_diameter: f32) -> Self {
        // Fine stepover for smooth scallop height (e.g. 10-15% of ball diameter)
        let stepover = (tool_diameter * 0.12).max(0.2);
        Self {
            op_type: CamOperationType::Parallel3DSurfacing,
            stepover,
            stepdown: 0.5,
            stock_to_leave: 0.0,
            clearance_z: stock_top_z + 10.0,
            retract_z: stock_top_z + 2.0,
            stock_top_z,
            stock_bottom_z,
            climb_milling: true,
            zigzag: true,
            peck_depth: 2.0,
            spindle_rpm: None,
            cutting_feed: None,
            plunge_feed: None,
        }
    }

    /// Default setup for a Peck Drilling operation.
    pub fn peck_drilling(stock_top_z: f32, hole_depth: f32, peck_depth: f32) -> Self {
        Self {
            op_type: CamOperationType::PeckDrilling,
            stepover: 0.0,
            stepdown: peck_depth.max(0.5),
            stock_to_leave: 0.0,
            clearance_z: stock_top_z + 10.0,
            retract_z: stock_top_z + 2.0,
            stock_top_z,
            stock_bottom_z: stock_top_z - hole_depth.abs(),
            climb_milling: true,
            zigzag: false,
            peck_depth: peck_depth.max(0.5),
            spindle_rpm: None,
            cutting_feed: None,
            plunge_feed: None,
        }
    }
}

impl Default for CamOpSettings {
    fn default() -> Self {
        Self::facing(0.0, -1.0, 6.0)
    }
}
