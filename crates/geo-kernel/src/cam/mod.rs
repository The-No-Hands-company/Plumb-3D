//! # CAM & CNC G-Code Toolpath Generator Subsystem
//!
//! Subsystem providing 2.5D facing, adaptive clearing roughing, 3D contoured
//! ball-end surfacing, peck drilling canned cycles, and RS-274 / Fanuc / Haas /
//! LinuxCNC / GRBL G-Code post-processing.

pub mod gcode;
pub mod operation;
pub mod tool;
pub mod toolpath;

pub use gcode::{GCodeConfig, GCodeDialect, GCodePostProcessor};
pub use operation::{CamOpSettings, CamOperationType};
pub use tool::{CncTool, CncToolType};
pub use toolpath::{
    generate_3d_surfacing_toolpath, generate_adaptive_roughing_toolpath,
    generate_drilling_toolpath, generate_facing_toolpath, CncMotionType,
    CncToolpath, CncToolpathPoint,
};

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::Vec3;
    use crate::primitives::Primitives;

    #[test]
    fn test_cnc_tool_speeds_and_feeds() {
        let tool = CncTool::flat_endmill(1, 10.0, 4, 12000.0, 2400.0);
        assert_eq!(tool.tool_type, CncToolType::FlatEndMill);
        assert_eq!(tool.flute_count, 4);

        // Vc = pi * 10 * 12000 / 1000 = 376.99 m/min
        let vc = tool.surface_speed_m_per_min();
        assert!((vc - 376.99).abs() < 1.0);

        // fz = 2400 / (12000 * 4) = 0.05 mm/tooth
        let fz = tool.feed_per_tooth_mm();
        assert!((fz - 0.05).abs() < 1e-4);

        let drill = CncTool::drill(2, 6.0, 118.0, 3000.0, 300.0);
        assert_eq!(drill.tool_type, CncToolType::Drill);
        assert_eq!(drill.point_angle_deg, 118.0);
    }

    #[test]
    fn test_facing_toolpath_generation() {
        let tool = CncTool::flat_endmill(1, 12.0, 4, 10000.0, 1800.0);
        let settings = CamOpSettings::facing(0.0, -2.0, tool.diameter);
        let stock_min = Vec3::new(-50.0, -40.0, -10.0);
        let stock_max = Vec3::new(50.0, 40.0, 0.0);

        let tp = generate_facing_toolpath(stock_min, stock_max, -2.0, &tool, &settings);
        assert!(!tp.points.is_empty());
        assert!(tp.total_cutting_distance_mm > 0.0);
        assert!(tp.total_rapid_distance_mm > 0.0);
        assert!(tp.total_time_secs() > 0.0);
        assert_eq!(tp.op_type, CamOperationType::Facing);
    }

    #[test]
    fn test_adaptive_roughing_generation() {
        let mesh = Primitives::create_cube(30.0);
        let tool = CncTool::flat_endmill(1, 6.0, 3, 15000.0, 1500.0);
        let mut settings = CamOpSettings::adaptive_roughing(0.0, -15.0, tool.diameter);
        settings.stepdown = 5.0;

        let stock_min = Vec3::new(-30.0, -30.0, -20.0);
        let stock_max = Vec3::new(30.0, 30.0, 0.0);

        let tp = generate_adaptive_roughing_toolpath(&mesh, stock_min, stock_max, &tool, &settings);
        assert!(!tp.points.is_empty());
        assert_eq!(tp.op_type, CamOperationType::AdaptiveRoughing);
        assert!(tp.total_cutting_distance_mm > 0.0);
    }

    #[test]
    fn test_3d_surfacing_toolpath() {
        let mesh = Primitives::create_cube(20.0);
        let tool = CncTool::ball_endmill(1, 6.0, 2, 16000.0, 2000.0);
        let mut settings = CamOpSettings::surfacing_3d(10.0, -10.0, tool.diameter);
        settings.stepover = 2.0;

        let tp = generate_3d_surfacing_toolpath(&mesh, &tool, &settings);
        assert!(!tp.points.is_empty());
        assert_eq!(tp.op_type, CamOperationType::Parallel3DSurfacing);
        assert!(tp.total_cutting_distance_mm > 0.0);
    }

    #[test]
    fn test_drilling_toolpath() {
        let tool = CncTool::drill(3, 5.0, 118.0, 4000.0, 400.0);
        let settings = CamOpSettings::peck_drilling(0.0, 15.0, 3.0);
        let holes = vec![
            Vec3::new(10.0, 10.0, 0.0),
            Vec3::new(-10.0, 10.0, 0.0),
            Vec3::new(0.0, -15.0, 0.0),
        ];

        let tp = generate_drilling_toolpath(&holes, 15.0, &tool, &settings);
        assert!(!tp.points.is_empty());
        assert_eq!(tp.op_type, CamOperationType::PeckDrilling);
        // 3 holes, each with multiple pecks
        assert!(tp.points.len() > 15);
    }

    #[test]
    fn test_gcode_generation_and_validation() {
        let tool = CncTool::flat_endmill(1, 8.0, 4, 12000.0, 1500.0);
        let settings = CamOpSettings::facing(0.0, -1.0, tool.diameter);
        let stock_min = Vec3::new(-20.0, -20.0, -5.0);
        let stock_max = Vec3::new(20.0, 20.0, 0.0);

        let tp = generate_facing_toolpath(stock_min, stock_max, -1.0, &tool, &settings);
        let config = GCodeConfig {
            dialect: GCodeDialect::StandardRs274,
            program_name: "TEST_FACE".to_string(),
            metric: true,
            use_work_coordinate_g54: true,
            include_coolant_m08: true,
            include_comments: true,
            line_numbers: false,
            line_number_increment: 10,
        };

        let gcode = GCodePostProcessor::generate(&tp, &config);
        assert!(gcode.contains("G90"));
        assert!(gcode.contains("G21"));
        assert!(gcode.contains("G54"));
        assert!(gcode.contains("T1 M06"));
        assert!(gcode.contains("S12000 M03"));
        assert!(gcode.contains("M08"));
        assert!(gcode.contains("M30"));

        let line_count = GCodePostProcessor::validate(&gcode).expect("Valid G-code");
        assert!(line_count > 10);
    }

    #[test]
    fn test_gcode_dialects() {
        let tool = CncTool::flat_endmill(2, 6.0, 3, 10000.0, 1200.0);
        let settings = CamOpSettings::facing(0.0, -1.0, tool.diameter);
        let tp = generate_facing_toolpath(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 10.0, 0.0),
            -1.0,
            &tool,
            &settings,
        );

        // Haas dialect with %
        let mut haas_cfg = GCodeConfig::default();
        haas_cfg.dialect = GCodeDialect::Haas;
        haas_cfg.line_numbers = true;
        let haas_code = GCodePostProcessor::generate(&tp, &haas_cfg);
        assert!(haas_code.starts_with('%'));
        assert!(haas_code.trim_end().ends_with('%'));
        assert!(haas_code.contains("N10"));

        // Grbl dialect
        let mut grbl_cfg = GCodeConfig::default();
        grbl_cfg.dialect = GCodeDialect::Grbl;
        let grbl_code = GCodePostProcessor::generate(&tp, &grbl_cfg);
        assert!(!grbl_code.contains("T2 M06")); // GRBL has no ATC
        assert!(grbl_code.contains("M30"));
    }
}
