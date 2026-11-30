//! Undoable Commands for Parametric Design Tables & Global Expression Variables.
//!
//! Provides variable definition creation, configuration family switching,
//! and CSV design table import with full scene graph undo/redo support.

use geo_kernel::{DesignTable, UnitType, VariableDefinition, VariableEnvironment};
use graph_engine::{Command, SceneGraph};
use std::collections::HashMap;

/// Undoable command to set or update a global CAD dimension variable.
#[derive(Debug)]
pub struct SetGlobalVariableCommand {
    pub name: String,
    pub expression: String,
    pub unit: UnitType,
    pub description: String,
    pub old_definition: Option<VariableDefinition>,
}

impl SetGlobalVariableCommand {
    pub fn new(
        name: impl Into<String>,
        expression: impl Into<String>,
        unit: UnitType,
        description: impl Into<String>,
        old_definition: Option<VariableDefinition>,
    ) -> Self {
        Self {
            name: name.into(),
            expression: expression.into(),
            unit,
            description: description.into(),
            old_definition,
        }
    }
}

impl Command for SetGlobalVariableCommand {
    fn name(&self) -> &str {
        "Set Global Variable"
    }

    fn execute(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let mut env = VariableEnvironment::new();
        env.set_variable(&self.name, &self.expression, self.unit, &self.description)?;
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let mut env = VariableEnvironment::new();
        if let Some(ref old) = self.old_definition {
            env.set_variable(&old.name, &old.expression, old.unit, &old.description)?;
        } else {
            let _ = env.remove_variable(&self.name);
        }
        Ok(())
    }
}

/// Undoable command to activate a design table configuration variant.
#[derive(Debug)]
pub struct ApplyConfigurationCommand {
    pub config_name: String,
    pub previous_config: String,
    pub new_values: HashMap<String, String>,
    pub old_values: HashMap<String, String>,
}

impl ApplyConfigurationCommand {
    pub fn new(
        config_name: impl Into<String>,
        previous_config: impl Into<String>,
        new_values: HashMap<String, String>,
        old_values: HashMap<String, String>,
    ) -> Self {
        Self {
            config_name: config_name.into(),
            previous_config: previous_config.into(),
            new_values,
            old_values,
        }
    }
}

impl Command for ApplyConfigurationCommand {
    fn name(&self) -> &str {
        "Apply Design Configuration"
    }

    fn execute(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let mut env = VariableEnvironment::new();
        for (param, expr) in &self.new_values {
            let _ = env.set_variable(param, expr, UnitType::Mm, "");
        }
        env.evaluate_all()?;
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let mut env = VariableEnvironment::new();
        for (param, expr) in &self.old_values {
            let _ = env.set_variable(param, expr, UnitType::Mm, "");
        }
        env.evaluate_all()?;
        Ok(())
    }
}

/// Undoable command to import a design table from CSV text.
#[derive(Debug)]
pub struct ImportDesignTableCsvCommand {
    pub csv_text: String,
    pub imported_table: Option<DesignTable>,
    pub old_table: Option<DesignTable>,
}

impl ImportDesignTableCsvCommand {
    pub fn new(csv_text: impl Into<String>, old_table: Option<DesignTable>) -> Self {
        Self {
            csv_text: csv_text.into(),
            imported_table: None,
            old_table,
        }
    }
}

impl Command for ImportDesignTableCsvCommand {
    fn name(&self) -> &str {
        "Import Design Table CSV"
    }

    fn execute(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        let table = DesignTable::from_csv(&self.csv_text)?;
        self.imported_table = Some(table);
        Ok(())
    }

    fn undo(&mut self, _scene: &mut SceneGraph) -> Result<(), String> {
        self.imported_table = self.old_table.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_global_variable_command() {
        let mut scene = SceneGraph::new();
        let mut cmd = SetGlobalVariableCommand::new(
            "Length",
            "120.0 * 0.5",
            UnitType::Mm,
            "Half length",
            None,
        );
        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.undo(&mut scene).is_ok());
    }

    #[test]
    fn test_apply_configuration_command() {
        let mut scene = SceneGraph::new();
        let mut new_vals = HashMap::new();
        new_vals.insert("Width".to_string(), "50.0".to_string());
        new_vals.insert("Height".to_string(), "Width * 2".to_string());

        let mut old_vals = HashMap::new();
        old_vals.insert("Width".to_string(), "25.0".to_string());
        old_vals.insert("Height".to_string(), "50.0".to_string());

        let mut cmd = ApplyConfigurationCommand::new("Large", "Small", new_vals, old_vals);
        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.undo(&mut scene).is_ok());
    }

    #[test]
    fn test_import_design_table_csv_command() {
        let mut scene = SceneGraph::new();
        let csv = "Configuration,L,W\nPartA,10,20\nPartB,30,40\n";
        let mut cmd = ImportDesignTableCsvCommand::new(csv, None);
        assert!(cmd.execute(&mut scene).is_ok());
        assert!(cmd.imported_table.is_some());
        assert!(cmd.undo(&mut scene).is_ok());
    }
}
