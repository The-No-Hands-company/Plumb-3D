//! CAM & CNC G-Code Toolpath Inspector Panel.
//!
//! Provides CNC tooling configuration, speeds & feeds calculations,
//! 2.5D facing, adaptive clearing roughing, 3D contoured ball-end surfacing,
//! peck drilling canned cycles, and RS-274 / Fanuc / Haas / LinuxCNC / GRBL post-processing.

use crate::commands::modeling::GenerateToolpathCommand;
use crate::state::AppState;
use crate::ui::actions::UiActions;
use geo_kernel::{
    CamOpSettings, CamOperationType, CncTool, CncToolpath, GCodeConfig, GCodeDialect,
};
use graph_engine::{Command, NodeData, NodeId};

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

pub fn draw_cam_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("CAM & CNC Toolpath Generator");
    ui.label(
        egui::RichText::new("3-Axis toolpaths, speeds & feeds, & RS-274 post-processing.")
            .small()
            .weak(),
    );
    ui.separator();

    let target_node_id = sel_id.or_else(|| {
        state.scene.nodes.iter().find_map(|(id, n)| {
            if matches!(n.data, NodeData::Mesh { .. }) {
                Some(id)
            } else {
                None
            }
        })
    });

    let node_id = match target_node_id {
        Some(id) => id,
        None => {
            ui.label(
                egui::RichText::new("Select a 3D solid mesh to generate toolpaths.").italics(),
            );
            return;
        }
    };

    let node_name = state
        .scene
        .nodes
        .get(node_id)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    ui.label(format!("Active Workpiece: {}", node_name));
    ui.add_space(4.0);

    let state_id = ui.make_persistent_id("cam_ui_state");
    let mut cam_state = ui
        .data_mut(|d| d.get_temp::<CamUiState>(state_id))
        .unwrap_or_default();

    // 1. Tool Selection & Speeds/Feeds
    ui.group(|ui| {
        ui.label(egui::RichText::new("1. CNC Tooling & Machining Physics").strong());

        ui.horizontal(|ui| {
            ui.label("Tool Preset:");
            let presets = [
                "6mm 4F Flat End Mill",
                "10mm 4F Flat End Mill",
                "6mm 2F Ball End Mill",
                "8mm Bull Nose R1.0",
                "6mm 90° Chamfer Mill",
                "5mm 118° Twist Drill",
            ];
            egui::ComboBox::from_id_salt("cam_tool_preset")
                .selected_text(presets[cam_state.tool_preset_idx.min(presets.len() - 1)])
                .show_ui(ui, |ui| {
                    for (idx, name) in presets.iter().enumerate() {
                        if ui
                            .selectable_value(&mut cam_state.tool_preset_idx, idx, *name)
                            .clicked()
                        {
                            match idx {
                                0 => {
                                    let t = CncTool::flat_endmill(1, 6.0, 4, 12000.0, 1200.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                    cam_state.stepover = t.diameter * 0.6;
                                }
                                1 => {
                                    let t = CncTool::flat_endmill(1, 10.0, 4, 10000.0, 1800.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                    cam_state.stepover = t.diameter * 0.6;
                                }
                                2 => {
                                    let t = CncTool::ball_endmill(2, 6.0, 2, 14000.0, 1500.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                    cam_state.stepover = t.diameter * 0.15;
                                    cam_state.op_type = CamOperationType::Parallel3DSurfacing;
                                }
                                3 => {
                                    let t = CncTool::bull_nose(3, 8.0, 1.0, 4, 11000.0, 1400.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                    cam_state.stepover = t.diameter * 0.5;
                                }
                                4 => {
                                    let t = CncTool::chamfer_mill(4, 6.0, 90.0, 8000.0, 800.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                }
                                5 => {
                                    let t = CncTool::drill(5, 5.0, 118.0, 3500.0, 350.0);
                                    cam_state.diameter = t.diameter;
                                    cam_state.flute_count = t.flute_count;
                                    cam_state.spindle_rpm = t.spindle_rpm;
                                    cam_state.cutting_feed = t.cutting_feed;
                                    cam_state.plunge_feed = t.plunge_feed;
                                    cam_state.op_type = CamOperationType::PeckDrilling;
                                }
                                _ => {}
                            }
                        }
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label("Tool #:");
            ui.add(egui::DragValue::new(&mut cam_state.tool_number).range(1..=99));
            ui.label("Dia (D):");
            ui.add(
                egui::DragValue::new(&mut cam_state.diameter)
                    .speed(0.1)
                    .range(0.5..=50.0)
                    .suffix(" mm"),
            );
            ui.label("Flutes (z):");
            ui.add(egui::DragValue::new(&mut cam_state.flute_count).range(1..=8));
        });

        ui.horizontal(|ui| {
            ui.label("Spindle (S):");
            ui.add(
                egui::DragValue::new(&mut cam_state.spindle_rpm)
                    .speed(100.0)
                    .range(500.0..=60000.0)
                    .suffix(" RPM"),
            );
            ui.label("Cut Feed (F):");
            ui.add(
                egui::DragValue::new(&mut cam_state.cutting_feed)
                    .speed(10.0)
                    .range(50.0..=15000.0)
                    .suffix(" mm/min"),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Plunge Feed (Fz):");
            ui.add(
                egui::DragValue::new(&mut cam_state.plunge_feed)
                    .speed(5.0)
                    .range(10.0..=5000.0)
                    .suffix(" mm/min"),
            );
        });

        // Cutting physics readouts
        let vc = std::f32::consts::PI * cam_state.diameter * cam_state.spindle_rpm / 1000.0;
        let fz = if cam_state.spindle_rpm > 0.0 && cam_state.flute_count > 0 {
            cam_state.cutting_feed / (cam_state.spindle_rpm * cam_state.flute_count as f32)
        } else {
            0.0
        };
        ui.label(
            egui::RichText::new(format!(
                "Surface Speed Vc = {:.1} m/min | Chip Load fz = {:.3} mm/tooth",
                vc, fz
            ))
            .small()
            .weak(),
        );
    });

    ui.add_space(4.0);

    // 2. Machining Operation & Settings
    ui.group(|ui| {
        ui.label(egui::RichText::new("2. Machining Strategy").strong());

        ui.horizontal(|ui| {
            ui.label("Operation:");
            egui::ComboBox::from_id_salt("cam_op_type")
                .selected_text(match cam_state.op_type {
                    CamOperationType::Facing => "Facing (Top Plane)",
                    CamOperationType::AdaptiveRoughing => "2.5D Adaptive Roughing",
                    CamOperationType::Parallel3DSurfacing => "3D Contoured Surfacing",
                    CamOperationType::PeckDrilling => "Peck Drilling (Canned Cycle)",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut cam_state.op_type,
                        CamOperationType::Facing,
                        "Facing (Top Plane)",
                    );
                    ui.selectable_value(
                        &mut cam_state.op_type,
                        CamOperationType::AdaptiveRoughing,
                        "2.5D Adaptive Roughing",
                    );
                    ui.selectable_value(
                        &mut cam_state.op_type,
                        CamOperationType::Parallel3DSurfacing,
                        "3D Contoured Surfacing",
                    );
                    ui.selectable_value(
                        &mut cam_state.op_type,
                        CamOperationType::PeckDrilling,
                        "Peck Drilling (Canned Cycle)",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Stepover (ae):");
            ui.add(
                egui::DragValue::new(&mut cam_state.stepover)
                    .speed(0.1)
                    .range(0.1..=cam_state.diameter)
                    .suffix(" mm"),
            );
            ui.label("Stepdown (ap):");
            ui.add(
                egui::DragValue::new(&mut cam_state.stepdown)
                    .speed(0.1)
                    .range(0.1..=20.0)
                    .suffix(" mm"),
            );
        });

        if cam_state.op_type == CamOperationType::AdaptiveRoughing {
            ui.horizontal(|ui| {
                ui.label("Stock to Leave:");
                ui.add(
                    egui::DragValue::new(&mut cam_state.stock_to_leave)
                        .speed(0.05)
                        .range(0.0..=5.0)
                        .suffix(" mm"),
                );
            });
        }

        if cam_state.op_type == CamOperationType::PeckDrilling {
            ui.horizontal(|ui| {
                ui.label("Peck Depth (Q):");
                ui.add(
                    egui::DragValue::new(&mut cam_state.peck_depth)
                        .speed(0.2)
                        .range(0.5..=10.0)
                        .suffix(" mm"),
                );
            });
        }

        ui.horizontal(|ui| {
            ui.label("Clearance Z:");
            ui.add(
                egui::DragValue::new(&mut cam_state.clearance_z)
                    .speed(0.5)
                    .range(1.0..=100.0)
                    .suffix(" mm"),
            );
            ui.label("Retract Z:");
            ui.add(
                egui::DragValue::new(&mut cam_state.retract_z)
                    .speed(0.2)
                    .range(0.5..=20.0)
                    .suffix(" mm"),
            );
            ui.checkbox(&mut cam_state.zigzag, "Zigzag");
        });
    });

    ui.add_space(4.0);

    // 3. Post-Processor & CNC Dialect
    ui.group(|ui| {
        ui.label(egui::RichText::new("3. CNC Post-Processor").strong());

        ui.horizontal(|ui| {
            ui.label("Dialect:");
            egui::ComboBox::from_id_salt("cam_dialect")
                .selected_text(match cam_state.dialect {
                    GCodeDialect::StandardRs274 => "Standard RS-274 / ISO",
                    GCodeDialect::Fanuc => "Fanuc 0i / 31i",
                    GCodeDialect::LinuxCnc => "LinuxCNC",
                    GCodeDialect::Grbl => "GRBL / TinyG",
                    GCodeDialect::Haas => "Haas VF Series",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut cam_state.dialect,
                        GCodeDialect::StandardRs274,
                        "Standard RS-274 / ISO",
                    );
                    ui.selectable_value(
                        &mut cam_state.dialect,
                        GCodeDialect::Fanuc,
                        "Fanuc 0i / 31i",
                    );
                    ui.selectable_value(&mut cam_state.dialect, GCodeDialect::LinuxCnc, "LinuxCNC");
                    ui.selectable_value(&mut cam_state.dialect, GCodeDialect::Grbl, "GRBL / TinyG");
                    ui.selectable_value(
                        &mut cam_state.dialect,
                        GCodeDialect::Haas,
                        "Haas VF Series",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Prog ID:");
            ui.text_edit_singleline(&mut cam_state.program_name);
            ui.checkbox(&mut cam_state.include_coolant, "Flood Coolant (M08)");
            ui.checkbox(&mut cam_state.line_numbers, "N-Blocks");
        });
    });

    ui.add_space(6.0);

    // 4. Generate Action
    ui.horizontal(|ui| {
        if ui
            .button(egui::RichText::new("⚡ Generate Toolpath & G-Code").strong())
            .clicked()
        {
            let tool = CncTool::flat_endmill(
                cam_state.tool_number,
                cam_state.diameter,
                cam_state.flute_count,
                cam_state.spindle_rpm,
                cam_state.cutting_feed,
            );

            let mut settings = CamOpSettings::facing(0.0, -cam_state.stepdown, cam_state.diameter);
            settings.op_type = cam_state.op_type;
            settings.stepover = cam_state.stepover;
            settings.stepdown = cam_state.stepdown;
            settings.stock_to_leave = cam_state.stock_to_leave;
            settings.clearance_z = cam_state.clearance_z;
            settings.retract_z = cam_state.retract_z;
            settings.zigzag = cam_state.zigzag;
            settings.peck_depth = cam_state.peck_depth;
            settings.plunge_feed = Some(cam_state.plunge_feed);
            settings.cutting_feed = Some(cam_state.cutting_feed);
            settings.spindle_rpm = Some(cam_state.spindle_rpm);

            let gcode_cfg = GCodeConfig {
                dialect: cam_state.dialect,
                program_name: cam_state.program_name.clone(),
                metric: true,
                use_work_coordinate_g54: true,
                include_coolant_m08: cam_state.include_coolant,
                include_comments: true,
                line_numbers: cam_state.line_numbers,
                line_number_increment: 10,
            };

            let mut cmd = GenerateToolpathCommand::new(node_id, tool, settings, gcode_cfg);
            if let Ok(()) = cmd.execute(&mut state.scene) {
                cam_state.last_toolpath = cmd.toolpath.clone();
                state.cam_toolpath = cmd.toolpath;
                cam_state.last_gcode = cmd.gcode;
                cam_state.status_msg =
                    Some("Toolpath & G-Code generated successfully!".to_string());
            } else {
                cam_state.status_msg = Some("Failed to generate toolpath".to_string());
            }
        }

        if let Some(ref gcode) = cam_state.last_gcode {
            if ui.button("📋 Copy G-Code").clicked() {
                ui.ctx().output_mut(|o| o.copied_text = gcode.clone());
                cam_state.status_msg = Some("G-Code copied to clipboard!".to_string());
            }

            if ui.button("💾 Export .nc File").clicked() {
                let filename = format!("{}.nc", cam_state.program_name);
                if std::fs::write(&filename, gcode).is_ok() {
                    cam_state.status_msg = Some(format!("Exported to {}", filename));
                } else {
                    cam_state.status_msg = Some("Failed to write .nc file".to_string());
                }
            }
        }
    });

    if let Some(ref msg) = cam_state.status_msg {
        ui.label(egui::RichText::new(msg).color(egui::Color32::from_rgb(80, 220, 120)));
    }

    ui.horizontal(|ui| {
        ui.checkbox(&mut state.show_cam_toolpath, "Show 3D Toolpath in Viewport");
        if state.cam_toolpath.is_some() && ui.button("Clear Toolpath").clicked() {
            state.cam_toolpath = None;
            cam_state.last_toolpath = None;
            cam_state.last_gcode = None;
        }
    });

    // 5. Toolpath Statistics & G-Code Viewer
    if let Some(ref tp) = cam_state.last_toolpath {
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.label(egui::RichText::new("Machining Metrics & Estimates").strong());
            ui.label(format!(
                "Points: {} | Cut Distance: {:.1} mm | Rapid Distance: {:.1} mm",
                tp.points.len(),
                tp.total_cutting_distance_mm,
                tp.total_rapid_distance_mm
            ));
            ui.label(format!(
                "Est. Cycle Time: {:.1} min ({:.0}s) [Cut: {:.1} min, Rapid: {:.1} min]",
                tp.total_time_secs() / 60.0,
                tp.total_time_secs(),
                tp.estimated_cutting_time_secs / 60.0,
                tp.estimated_rapid_time_secs / 60.0
            ));
        });
    }

    if let Some(ref gcode) = cam_state.last_gcode {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("G-Code Preview:").strong());
        let preview_lines: Vec<&str> = gcode.lines().take(40).collect();
        let preview_text = preview_lines.join("\n");
        egui::ScrollArea::vertical()
            .max_height(140.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut preview_text.as_str())
                        .font(egui::TextStyle::Monospace)
                        .interactive(false)
                        .desired_width(f32::INFINITY),
                );
            });
    }

    ui.data_mut(|d| d.insert_temp(state_id, cam_state));
}
