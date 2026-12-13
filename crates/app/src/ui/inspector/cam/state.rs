//! CAM & CNC G-Code Toolpath Inspector Panel.
//!
//! Provides CNC tooling configuration, speeds & feeds calculations,
//! 2.5D facing, adaptive clearing roughing, 3D contoured ball-end surfacing,
//! peck drilling canned cycles, and RS-274 / Fanuc / Haas / LinuxCNC / GRBL post-processing.

use geo_kernel::{
    CamOperationType, CncToolpath, GCodeDialect,
};

/// Persistent UI state for the CAM Toolpath & Post-Processor panel.
#[derive(Debug, Clone)]
pub struct CamUiState {
    pub tool_preset_idx: usize,
    pub tool_number: u32,
    pub diameter: f32,
    pub flute_count: u32,
    pub spindle_rpm: f32,
    pub cutting_feed: f32,
    pub plunge_feed: f32,

    pub op_type: CamOperationType,
    pub stepover: f32,
    pub stepdown: f32,
    pub stock_to_leave: f32,
    pub clearance_z: f32,
    pub retract_z: f32,
    pub zigzag: bool,
    pub peck_depth: f32,

    pub dialect: GCodeDialect,
    pub program_name: String,
    pub include_coolant: bool,
    pub line_numbers: bool,

    pub last_toolpath: Option<CncToolpath>,
    pub last_gcode: Option<String>,
    pub status_msg: Option<String>,
}

impl Default for CamUiState {
    fn default() -> Self {
        Self {
            tool_preset_idx: 0,
            tool_number: 1,
            diameter: 6.0,
            flute_count: 4,
            spindle_rpm: 12000.0,
            cutting_feed: 1200.0,
            plunge_feed: 400.0,

            op_type: CamOperationType::Facing,
            stepover: 3.5,
            stepdown: 1.5,
            stock_to_leave: 0.0,
            clearance_z: 10.0,
            retract_z: 2.0,
            zigzag: true,
            peck_depth: 2.0,

            dialect: GCodeDialect::StandardRs274,
            program_name: "1001".to_string(),
            include_coolant: true,
            line_numbers: false,

            last_toolpath: None,
            last_gcode: None,
            status_msg: None,
        }
    }
}

