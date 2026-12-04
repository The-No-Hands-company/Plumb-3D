//! RS-274 CNC Post-Processor & Industrial G-Code Export Engine.
//!
//! Formats toolpaths into ready-to-run `.nc` and `.gcode` programs for
//! Standard RS-274, Fanuc, LinuxCNC, GRBL, and Haas CNC machine controllers.

use super::toolpath::{CncMotionType, CncToolpath};
use std::fmt::Write;

/// CNC machine controller dialect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GCodeDialect {
    /// Universal standard RS-274 / ISO 6983 G-code.
    StandardRs274,
    /// Fanuc 0i / 31i series industrial machining center dialect.
    Fanuc,
    /// LinuxCNC / Machinekit open-source motion controller.
    LinuxCnc,
    /// GRBL / TinyG desktop 3-axis CNC router and mill firmware.
    Grbl,
    /// Haas Automation VF-series CNC vertical machining center.
    Haas,
}

/// Post-processor configuration options.
#[derive(Debug, Clone, PartialEq)]
pub struct GCodeConfig {
    /// Target CNC machine controller dialect.
    pub dialect: GCodeDialect,
    /// Program identifier or name (e.g. "1001" or "PART_FACING").
    pub program_name: String,
    /// True for metric millimeters (G21); false for inches (G20).
    pub metric: bool,
    /// Emit G54 workpiece coordinate system origin.
    pub use_work_coordinate_g54: bool,
    /// Emit flood coolant activation (M08) and deactivation (M09).
    pub include_coolant_m08: bool,
    /// Emit descriptive comments for setup, tools, and operations.
    pub include_comments: bool,
    /// Emit sequential block line numbers (N10, N20, etc.).
    pub line_numbers: bool,
    /// Line number increment interval (typically 10).
    pub line_number_increment: u32,
}

impl Default for GCodeConfig {
    fn default() -> Self {
        Self {
            dialect: GCodeDialect::StandardRs274,
            program_name: "1001".to_string(),
            metric: true,
            use_work_coordinate_g54: true,
            include_coolant_m08: true,
            include_comments: true,
            line_numbers: false,
            line_number_increment: 10,
        }
    }
}

/// G-Code Post-Processor formatting toolpaths into standard CNC instruction programs.
pub struct GCodePostProcessor;

impl GCodePostProcessor {
    /// Generates a complete G-Code program string from a toolpath and configuration.
    pub fn generate(toolpath: &CncToolpath, config: &GCodeConfig) -> String {
        let mut out = String::with_capacity(toolpath.points.len() * 48 + 512);
        let mut line_num = config.line_number_increment;

        let emit_line = |buffer: &mut String, line: &str, line_numbers: bool, num: &mut u32| {
            if line_numbers && !line.starts_with('%') && !line.is_empty() {
                let _ = writeln!(buffer, "N{} {}", *num, line);
                *num += config.line_number_increment;
            } else {
                let _ = writeln!(buffer, "{}", line);
            }
        };

        // 1. Program Header & Safety Blocks
        if config.dialect == GCodeDialect::Haas {
            emit_line(&mut out, "%", false, &mut line_num);
        }

        if config.include_comments {
            emit_line(
                &mut out,
                &format!("(Program: {})", config.program_name),
                config.line_numbers,
                &mut line_num,
            );
            emit_line(
                &mut out,
                &format!(
                    "(Tool: T{} - {})",
                    toolpath.tool.tool_number, toolpath.tool.name
                ),
                config.line_numbers,
                &mut line_num,
            );
            emit_line(
                &mut out,
                &format!(
                    "(Dia: {:.3}mm, RPM: {:.0}, Feed: {:.1} mm/min)",
                    toolpath.tool.diameter, toolpath.tool.spindle_rpm, toolpath.tool.cutting_feed
                ),
                config.line_numbers,
                &mut line_num,
            );
            emit_line(
                &mut out,
                &format!(
                    "(Est. Cycle Time: {:.1} min, Total Travel: {:.1} mm)",
                    toolpath.total_time_secs() / 60.0,
                    toolpath.total_distance_mm()
                ),
                config.line_numbers,
                &mut line_num,
            );
        }

        // Dialect-specific safety block
        match config.dialect {
            GCodeDialect::Fanuc | GCodeDialect::Haas => {
                emit_line(
                    &mut out,
                    &format!("O{}", config.program_name),
                    false,
                    &mut line_num,
                );
                let units = if config.metric { "G21" } else { "G20" };
                emit_line(
                    &mut out,
                    &format!("G90 G17 {} G40 G49 G80", units),
                    config.line_numbers,
                    &mut line_num,
                );
            }
            GCodeDialect::LinuxCnc | GCodeDialect::StandardRs274 => {
                let units = if config.metric { "G21" } else { "G20" };
                emit_line(
                    &mut out,
                    &format!("G90 G17 {} G94", units),
                    config.line_numbers,
                    &mut line_num,
                );
            }
            GCodeDialect::Grbl => {
                let units = if config.metric { "G21" } else { "G20" };
                emit_line(
                    &mut out,
                    &format!("G90 {}", units),
                    config.line_numbers,
                    &mut line_num,
                );
            }
        }

        // Work coordinate system
        if config.use_work_coordinate_g54 && config.dialect != GCodeDialect::Grbl {
            emit_line(&mut out, "G54", config.line_numbers, &mut line_num);
        }

        // Tool change and spindle activation
        if config.dialect != GCodeDialect::Grbl {
            emit_line(
                &mut out,
                &format!("T{} M06", toolpath.tool.tool_number),
                config.line_numbers,
                &mut line_num,
            );
        }

        emit_line(
            &mut out,
            &format!("S{:.0} M03", toolpath.tool.spindle_rpm),
            config.line_numbers,
            &mut line_num,
        );

        if config.include_coolant_m08 {
            emit_line(&mut out, "M08", config.line_numbers, &mut line_num);
        }

        // 2. Coordinate Motion Stream
        let mut last_motion: Option<CncMotionType> = None;
        let mut last_x: Option<f32> = None;
        let mut last_y: Option<f32> = None;
        let mut last_z: Option<f32> = None;
        let mut last_feed: Option<f32> = None;

        for pt in &toolpath.points {
            let motion_code = match pt.motion {
                CncMotionType::Rapid | CncMotionType::Retract => "G00",
                CncMotionType::Linear | CncMotionType::Plunge => "G01",
                CncMotionType::ArcCw => "G02",
                CncMotionType::ArcCcw => "G03",
                CncMotionType::Dwell => "G04",
            };

            let motion_changed = last_motion != Some(pt.motion);
            let mut line = String::new();

            if motion_changed {
                line.push_str(motion_code);
            }

            let mut coords = String::new();
            if last_x.is_none_or(|x| (x - pt.position.x).abs() > 1e-4) {
                let _ = write!(coords, " X{:.3}", pt.position.x);
                last_x = Some(pt.position.x);
            }
            if last_y.is_none_or(|y| (y - pt.position.y).abs() > 1e-4) {
                let _ = write!(coords, " Y{:.3}", pt.position.y);
                last_y = Some(pt.position.y);
            }
            if last_z.is_none_or(|z| (z - pt.position.z).abs() > 1e-4) {
                let _ = write!(coords, " Z{:.3}", pt.position.z);
                last_z = Some(pt.position.z);
            }

            // Arc center incremental offsets (I, J)
            if let Some(arc) = pt.arc_center_offset {
                let _ = write!(coords, " I{:.3} J{:.3}", arc.x, arc.y);
            }

            // Feed rate: only for cutting motions (G01, G02, G03) when changed
            if pt.motion != CncMotionType::Rapid && pt.motion != CncMotionType::Retract {
                if last_feed.is_none_or(|f| (f - pt.feed_rate).abs() > 1e-2) {
                    let _ = write!(coords, " F{:.1}", pt.feed_rate);
                    last_feed = Some(pt.feed_rate);
                }
            }

            if coords.is_empty() && !motion_changed {
                continue;
            }

            if line.is_empty() {
                line.push_str(coords.trim_start());
            } else {
                line.push_str(&coords);
            }

            emit_line(&mut out, &line, config.line_numbers, &mut line_num);
            last_motion = Some(pt.motion);
        }

        // 3. Program Footer & Safe Shutdown
        if config.include_coolant_m08 {
            emit_line(&mut out, "M09", config.line_numbers, &mut line_num);
        }
        emit_line(&mut out, "M05", config.line_numbers, &mut line_num);

        match config.dialect {
            GCodeDialect::Fanuc | GCodeDialect::Haas => {
                emit_line(&mut out, "G91 G28 Z0.", config.line_numbers, &mut line_num);
                emit_line(&mut out, "G90", config.line_numbers, &mut line_num);
                emit_line(&mut out, "M30", config.line_numbers, &mut line_num);
                if config.dialect == GCodeDialect::Haas {
                    emit_line(&mut out, "%", false, &mut line_num);
                }
            }
            GCodeDialect::LinuxCnc | GCodeDialect::StandardRs274 => {
                emit_line(&mut out, "M30", config.line_numbers, &mut line_num);
            }
            GCodeDialect::Grbl => {
                emit_line(&mut out, "M30", config.line_numbers, &mut line_num);
            }
        }

        out
    }

    /// Validates a generated G-code text string for basic structural sanity.
    #[must_use = "handle or propagate the result"]
    pub fn validate(gcode: &str) -> Result<usize, String> {
        let lines: Vec<&str> = gcode.lines().collect();
        if lines.is_empty() {
            return Err("G-code program is empty".to_string());
        }

        let has_end = lines.iter().any(|l| l.contains("M30") || l.contains("M02"));
        if !has_end {
            return Err("G-code program is missing program end (M30/M02)".to_string());
        }

        let has_motion = lines.iter().any(|l| l.contains("G0") || l.contains("G1"));
        if !has_motion {
            return Err("G-code program contains no coordinate motion commands".to_string());
        }

        Ok(lines.len())
    }
}
