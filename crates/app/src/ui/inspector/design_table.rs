//! Parametric Design Tables & Global Expression Variables Inspector Panel.
//!
//! Provides algebraic formula evaluation for dimensions, physical unit conversions,
//! dependency cycle checking, and part configuration family management with CSV interchange.

use crate::commands::modeling::{ApplyConfigurationCommand, SetGlobalVariableCommand};
use crate::state::AppState;
use crate::ui::actions::UiActions;
use geo_kernel::{DesignConfiguration, DesignTable, UnitType, VariableEnvironment};
use graph_engine::Command;
use std::collections::HashMap;

/// Persistent UI state for the Design Tables & Global Variables panel.
#[derive(Debug, Clone)]
pub struct DesignTableUiState {
    pub env: VariableEnvironment,
    pub table: DesignTable,
    pub new_var_name: String,
    pub new_var_expr: String,
    pub new_var_unit_idx: usize,
    pub new_var_desc: String,
    pub new_config_name: String,
    pub active_tab_idx: usize,
    pub status_msg: Option<String>,
}

impl Default for DesignTableUiState {
    fn default() -> Self {
        let mut env = VariableEnvironment::new();
        // Setup initial default CAD parameters
        let _ = env.set_variable("Length", "100.0", UnitType::Mm, "Overall part length");
        let _ = env.set_variable("Width", "Length * 0.6", UnitType::Mm, "Base width");
        let _ = env.set_variable("Thickness", "3.0", UnitType::Mm, "Wall thickness");
        let _ = env.set_variable(
            "HoleDia",
            "Thickness * 2.0",
            UnitType::Mm,
            "Mounting hole diameter",
        );

        let mut table = DesignTable::new();
        table.parameter_names = vec![
            "Length".into(),
            "Width".into(),
            "Thickness".into(),
            "HoleDia".into(),
        ];

        let mut c_small = DesignConfiguration::new("Small");
        c_small.values.insert("Length".into(), "60.0".into());
        c_small.values.insert("Width".into(), "36.0".into());
        c_small.values.insert("Thickness".into(), "2.0".into());
        c_small.values.insert("HoleDia".into(), "4.0".into());
        table.add_configuration(c_small);

        let mut c_med = DesignConfiguration::new("Medium");
        c_med.values.insert("Length".into(), "100.0".into());
        c_med.values.insert("Width".into(), "60.0".into());
        c_med.values.insert("Thickness".into(), "3.0".into());
        c_med.values.insert("HoleDia".into(), "6.0".into());
        table.add_configuration(c_med);

        let mut c_large = DesignConfiguration::new("Large");
        c_large.values.insert("Length".into(), "160.0".into());
        c_large.values.insert("Width".into(), "96.0".into());
        c_large.values.insert("Thickness".into(), "4.5".into());
        c_large.values.insert("HoleDia".into(), "9.0".into());
        table.add_configuration(c_large);

        Self {
            env,
            table,
            new_var_name: String::new(),
            new_var_expr: String::new(),
            new_var_unit_idx: 0,
            new_var_desc: String::new(),
            new_config_name: String::new(),
            active_tab_idx: 0,
            status_msg: None,
        }
    }
}

pub fn draw_design_table_panel(ui: &mut egui::Ui, state: &mut AppState, _actions: &mut UiActions) {
    ui.heading("Design Tables & Variables");
    ui.label(
        egui::RichText::new("Algebraic dimension expressions & part family configuration tables.")
            .small()
            .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("design_table_ui_state");
    let mut dt_state = ui
        .data_mut(|d| d.get_temp::<DesignTableUiState>(state_id))
        .unwrap_or_default();

    // Mode tabs: Global Variables vs Configuration Table
    ui.horizontal(|ui| {
        ui.selectable_value(&mut dt_state.active_tab_idx, 0, "Global Variables");
        ui.selectable_value(&mut dt_state.active_tab_idx, 1, "Design Configurations");
    });
    ui.separator();

    let unit_options = [
        ("mm", UnitType::Mm),
        ("cm", UnitType::Cm),
        ("m", UnitType::M),
        ("in", UnitType::In),
        ("ft", UnitType::Ft),
        ("deg", UnitType::Deg),
        ("rad", UnitType::Rad),
    ];

    if dt_state.active_tab_idx == 0 {
        // --- 1. Global Variables & Expressions ---
        ui.group(|ui| {
            ui.label(egui::RichText::new("Define New Dimension Variable").strong());

            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.add(egui::TextEdit::singleline(&mut dt_state.new_var_name).desired_width(90.0));

                ui.label("Formula:");
                ui.add(egui::TextEdit::singleline(&mut dt_state.new_var_expr).desired_width(120.0));

                ui.label("Unit:");
                egui::ComboBox::from_id_salt("var_unit_combo")
                    .selected_text(
                        unit_options[dt_state.new_var_unit_idx.min(unit_options.len() - 1)].0,
                    )
                    .show_ui(ui, |ui| {
                        for (idx, (label, _)) in unit_options.iter().enumerate() {
                            ui.selectable_value(&mut dt_state.new_var_unit_idx, idx, *label);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("Description:");
                ui.add(egui::TextEdit::singleline(&mut dt_state.new_var_desc).desired_width(180.0));

                if ui.button("➕ Add Variable").clicked() {
                    let name = dt_state.new_var_name.trim().to_string();
                    let expr = dt_state.new_var_expr.trim().to_string();
                    if !name.is_empty() && !expr.is_empty() {
                        let unit = unit_options[dt_state.new_var_unit_idx].1;
                        let old = dt_state.env.variables.get(&name).cloned();
                        let mut cmd = SetGlobalVariableCommand::new(
                            &name,
                            &expr,
                            unit,
                            &dt_state.new_var_desc,
                            old,
                        );
                        if cmd.execute(&mut state.scene).is_ok() {
                            let _ = dt_state.env.set_variable(
                                &name,
                                &expr,
                                unit,
                                &dt_state.new_var_desc,
                            );
                            dt_state.new_var_name.clear();
                            dt_state.new_var_expr.clear();
                            dt_state.new_var_desc.clear();
                            dt_state.status_msg =
                                Some(format!("Variable '{}' added successfully", name));
                        } else {
                            dt_state.status_msg =
                                Some("Evaluation failed (syntax or cycle)".to_string());
                        }
                    }
                }
            });
        });

        ui.add_space(6.0);
        ui.label(egui::RichText::new("Variable Dependency Table").strong());

        let mut to_remove = None;
        let mut to_update = None;

        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                for key in dt_state.env.order.clone() {
                    if let Some(var) = dt_state.env.variables.get(&key).cloned() {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                // Status icon
                                if var.is_valid {
                                    ui.label(
                                        egui::RichText::new("✔")
                                            .color(egui::Color32::from_rgb(80, 220, 100)),
                                    );
                                } else {
                                    ui.label(
                                        egui::RichText::new("✖")
                                            .color(egui::Color32::from_rgb(220, 80, 80)),
                                    );
                                }

                                ui.label(egui::RichText::new(&var.name).strong());
                                ui.label("=");

                                let mut formula = var.expression.clone();
                                if ui
                                    .add(
                                        egui::TextEdit::singleline(&mut formula)
                                            .desired_width(110.0),
                                    )
                                    .changed()
                                {
                                    to_update = Some((
                                        var.name.clone(),
                                        formula,
                                        var.unit,
                                        var.description.clone(),
                                    ));
                                }

                                if var.is_valid {
                                    let unit_lbl = match var.unit {
                                        UnitType::Mm => "mm",
                                        UnitType::Cm => "cm",
                                        UnitType::M => "m",
                                        UnitType::In => "in",
                                        UnitType::Ft => "ft",
                                        UnitType::Deg => "°",
                                        UnitType::Rad => "rad",
                                    };
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.2} {}",
                                            var.evaluated_value, unit_lbl
                                        ))
                                        .color(egui::Color32::from_rgb(100, 200, 255)),
                                    );
                                } else if let Some(ref err) = var.error_message {
                                    ui.label(
                                        egui::RichText::new(err)
                                            .color(egui::Color32::from_rgb(240, 100, 100))
                                            .small(),
                                    );
                                }

                                if ui.small_button("Del").clicked() {
                                    to_remove = Some(var.name.clone());
                                }
                            });

                            if !var.description.is_empty() {
                                ui.label(egui::RichText::new(&var.description).small().weak());
                            }
                        });
                    }
                }
            });

        if let Some((name, expr, unit, desc)) = to_update {
            if dt_state.env.set_variable(&name, &expr, unit, &desc).is_ok() {
                let pairs: Vec<(String, f32)> = dt_state
                    .env
                    .variables
                    .values()
                    .filter(|v| v.is_valid)
                    .map(|v| (v.name.clone(), v.evaluated_value as f32))
                    .collect();
                let n = state.apply_design_table_variables(&pairs);
                if n > 0 {
                    dt_state.status_msg = Some(format!("Synced '{}' -> {} 3D parameter(s)", name, n));
                }
            }
        }

        if ui.button("Sync Variables -> 3D Model").clicked() {
            let pairs: Vec<(String, f32)> = dt_state
                .env
                .variables
                .values()
                .filter(|v| v.is_valid)
                .map(|v| (v.name.clone(), v.evaluated_value as f32))
                .collect();
            let n = state.apply_design_table_variables(&pairs);
            dt_state.status_msg = Some(format!("Synced {} variable binding(s) to 3D Model", n));
        }

        if let Some(name) = to_remove {
            let _ = dt_state.env.remove_variable(&name);
            dt_state.status_msg = Some(format!("Removed variable '{}'", name));
        }
    } else {
        // --- 2. Design Configurations Table ---
        let mut to_activate = None;

        ui.group(|ui| {
            ui.label(egui::RichText::new("Part Family Configurations").strong());

            ui.horizontal(|ui| {
                ui.label("Active Variant:");
                let cur = dt_state.table.active_configuration.clone();
                egui::ComboBox::from_id_salt("config_select_combo")
                    .selected_text(&cur)
                    .show_ui(ui, |ui| {
                        for cfg in &dt_state.table.configurations {
                            if ui.selectable_label(cfg.name == cur, &cfg.name).clicked() {
                                to_activate = Some(cfg.name.clone());
                            }
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("New Variant Name:");
                ui.add(
                    egui::TextEdit::singleline(&mut dt_state.new_config_name).desired_width(100.0),
                );

                if ui.button("➕ Add Configuration").clicked() {
                    let name = dt_state.new_config_name.trim().to_string();
                    if !name.is_empty()
                        && !dt_state.table.configurations.iter().any(|c| c.name == name)
                    {
                        let mut cfg = DesignConfiguration::new(&name);
                        for p in &dt_state.table.parameter_names {
                            let cur_val = dt_state
                                .env
                                .variables
                                .get(p)
                                .map(|v| v.expression.clone())
                                .unwrap_or_default();
                            cfg.values.insert(p.clone(), cur_val);
                        }
                        dt_state.table.add_configuration(cfg);
                        dt_state.new_config_name.clear();
                        dt_state.status_msg = Some(format!("Added configuration '{}'", name));
                    }
                }
            });
        });

        ui.add_space(6.0);
        ui.label(egui::RichText::new("Configuration Variant Table").strong());

        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("config_matrix_grid")
                .striped(true)
                .show(ui, |ui| {
                    // Header
                    ui.label(egui::RichText::new("Variant").strong());
                    for p in &dt_state.table.parameter_names {
                        ui.label(egui::RichText::new(p).strong());
                    }
                    ui.label(egui::RichText::new("Action").strong());
                    ui.end_row();

                    let active_cfg = dt_state.table.active_configuration.clone();
                    for cfg in &mut dt_state.table.configurations {
                        let is_active = cfg.name == active_cfg;
                        let row_label = if is_active {
                            egui::RichText::new(format!("● {}", cfg.name))
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 120))
                        } else {
                            egui::RichText::new(&cfg.name)
                        };
                        ui.label(row_label);

                        for p in &dt_state.table.parameter_names {
                            let mut val = cfg
                                .values
                                .entry(p.clone())
                                .or_insert_with(String::new)
                                .clone();
                            if ui
                                .add(egui::TextEdit::singleline(&mut val).desired_width(70.0))
                                .changed()
                            {
                                cfg.values.insert(p.clone(), val);
                            }
                        }

                        if is_active {
                            ui.label(egui::RichText::new("ACTIVE").small().weak());
                        } else if ui.button("Activate").clicked() {
                            to_activate = Some(cfg.name.clone());
                        }
                        ui.end_row();
                    }
                });
        });

        if let Some(target) = to_activate {
            let cur = dt_state.table.active_configuration.clone();
            if let Some(cfg) = dt_state
                .table
                .configurations
                .iter()
                .find(|c| c.name == target)
                .cloned()
            {
                let mut cmd = ApplyConfigurationCommand::new(
                    &target,
                    &cur,
                    cfg.values.clone(),
                    HashMap::new(),
                );
                let _ = cmd.execute(&mut state.scene);
                let _ = dt_state
                    .table
                    .set_active_configuration(&target, &mut dt_state.env);
                let pairs: Vec<(String, f32)> = dt_state
                    .env
                    .variables
                    .values()
                    .filter(|v| v.is_valid)
                    .map(|v| (v.name.clone(), v.evaluated_value as f32))
                    .collect();
                let n = state.apply_design_table_variables(&pairs);
                dt_state.status_msg = Some(format!("Activated '{}' (synced {} 3D param(s))", target, n));
            }
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Copy Table CSV").clicked() {
                let csv = dt_state.table.to_csv();
                ui.ctx().output_mut(|o| o.copied_text = csv);
                dt_state.status_msg = Some("CSV copied to clipboard".to_string());
            }

            if ui.button("Export .csv File").clicked() {
                let csv = dt_state.table.to_csv();
                if std::fs::write("design_table.csv", csv).is_ok() {
                    dt_state.status_msg = Some("Exported to design_table.csv".to_string());
                }
            }

            if ui.button("⚡ Load Fastener Table Preset").clicked() {
                let csv = "Configuration,Diameter,Pitch,HeadDia,HeadHeight\nM3,3.0,0.5,5.5,3.0\nM4,4.0,0.7,7.0,4.0\nM5,5.0,0.8,8.5,5.0\nM6,6.0,1.0,10.0,6.0\nM8,8.0,1.25,13.0,8.0\nM10,10.0,1.5,16.0,10.0\n";
                if let Ok(table) = DesignTable::from_csv(csv) {
                    dt_state.table = table;
                    let _ = dt_state.table.set_active_configuration("M6", &mut dt_state.env);
                    dt_state.status_msg = Some("Loaded Metric Fastener Part Family".to_string());
                }
            }
        });
    }

    if let Some(ref msg) = dt_state.status_msg {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(msg)
                .color(egui::Color32::from_rgb(100, 220, 150))
                .small(),
        );
    }

    ui.data_mut(|d| d.insert_temp(state_id, dt_state));
}
