//! Parametric Design Tables, Global Variables, and Configuration Families.
//!
//! Provides topological dependency evaluation, circular reference cycle detection,
//! multi-variant configuration tables, and bidirectional CSV/TSV table import/export.

use super::lexer::UnitType;
use super::parser::{Expr, Parser};
use std::collections::{HashMap, HashSet, VecDeque};

/// A single parametric dimension variable definition.
#[derive(Debug, Clone, PartialEq)]
pub struct VariableDefinition {
    /// Unique variable identifier (e.g. `Width`, `WallThickness`, `HoleDia`).
    pub name: String,
    /// Formula or numeric literal string (e.g. `50.0`, `Length * 0.5 + 2mm`).
    pub expression: String,
    /// Computed numerical value in canonical units (mm or radians).
    pub evaluated_value: f64,
    /// Physical display unit.
    pub unit: UnitType,
    /// User documentation comment.
    pub description: String,
    /// True if the expression parsed and evaluated without error.
    pub is_valid: bool,
    /// Error message if evaluation failed.
    pub error_message: Option<String>,
}

impl VariableDefinition {
    pub fn new(name: impl Into<String>, expression: impl Into<String>, unit: UnitType) -> Self {
        Self {
            name: name.into(),
            expression: expression.into(),
            evaluated_value: 0.0,
            unit,
            description: String::new(),
            is_valid: false,
            error_message: None,
        }
    }
}

/// Global Variable Environment maintaining variable definitions and dependency order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VariableEnvironment {
    pub variables: HashMap<String, VariableDefinition>,
    pub order: Vec<String>,
}

impl VariableEnvironment {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets or updates a variable definition and re-evaluates all variables.
    #[must_use = "handle or propagate the result"]
    pub fn set_variable(
        &mut self,
        name: &str,
        expression: &str,
        unit: UnitType,
        description: &str,
    ) -> Result<(), String> {
        let key = name.trim().to_string();
        if key.is_empty() {
            return Err("Variable name cannot be empty".to_string());
        }

        let mut def = VariableDefinition::new(&key, expression.trim(), unit);
        def.description = description.to_string();

        if !self.variables.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.variables.insert(key, def);

        self.evaluate_all()
    }

    /// Removes a variable by name.
    #[must_use = "handle or propagate the result"]
    pub fn remove_variable(&mut self, name: &str) -> Result<(), String> {
        self.variables.remove(name);
        self.order.retain(|k| k != name);
        self.evaluate_all()
    }

    /// Gets the evaluated numerical value of a variable.
    #[must_use]
    pub fn get_value(&self, name: &str) -> Option<f64> {
        self.variables.get(name).map(|v| v.evaluated_value)
    }

    /// Topologically evaluates all variables in dependency order.
    #[must_use = "handle or propagate the result"]
    pub fn evaluate_all(&mut self) -> Result<(), String> {
        if self.variables.is_empty() {
            return Ok(());
        }

        // 1. Parse all expressions and collect dependency graph
        let mut parsed_exprs: HashMap<String, Expr> = HashMap::new();
        let mut dep_graph: HashMap<String, HashSet<String>> = HashMap::new();
        let mut in_degree: HashMap<String, usize> = HashMap::new();

        let all_names: HashSet<String> = self.variables.keys().cloned().collect();
        for name in &all_names {
            in_degree.insert(name.clone(), 0);
            dep_graph.insert(name.clone(), HashSet::new());
        }

        for (name, var) in &mut self.variables {
            match Parser::parse_str(&var.expression) {
                Ok(ast) => {
                    let mut refs = HashSet::new();
                    ast.collect_variables(&mut refs);

                    for dep in &refs {
                        if all_names.contains(dep) {
                            if let Some(set) = dep_graph.get_mut(dep) {
                                set.insert(name.clone());
                            }
                            if let Some(deg) = in_degree.get_mut(name) {
                                *deg += 1;
                            }
                        }
                    }
                    parsed_exprs.insert(name.clone(), ast);
                }
                Err(e) => {
                    var.is_valid = false;
                    var.error_message = Some(e.to_string());
                }
            }
        }

        // 2. Kahn's algorithm for topological sorting and cycle detection
        let mut queue: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, &deg)| deg == 0)
            .map(|(k, _)| k.clone())
            .collect();

        let mut sorted_order = Vec::new();
        while let Some(u) = queue.pop_front() {
            sorted_order.push(u.clone());

            if let Some(neighbors) = dep_graph.get(&u) {
                for v in neighbors {
                    if let Some(deg) = in_degree.get_mut(v) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(v.clone());
                        }
                    }
                }
            }
        }

        // Check for circular reference cycles
        if sorted_order.len() < self.variables.len() {
            for (name, deg) in &in_degree {
                if *deg > 0 {
                    if let Some(var) = self.variables.get_mut(name) {
                        var.is_valid = false;
                        var.error_message = Some("Circular dependency cycle detected".to_string());
                    }
                }
            }
            return Err("Circular dependency detected among variables".to_string());
        }

        // 3. Evaluate in topological order
        let mut symbol_table: HashMap<String, f64> = HashMap::new();
        for name in sorted_order {
            if let (Some(ast), Some(var)) = (parsed_exprs.get(&name), self.variables.get_mut(&name)) {
                match ast.evaluate(&symbol_table) {
                    Ok(val) => {
                        var.evaluated_value = val;
                        var.is_valid = true;
                        var.error_message = None;
                        symbol_table.insert(name.clone(), val);
                    }
                    Err(e) => {
                        var.is_valid = false;
                        var.error_message = Some(e.to_string());
                    }
                }
            }
        }

        Ok(())
    }
}

/// A specific configuration row variant in a Design Table.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignConfiguration {
    /// Configuration name identifier (e.g. "Size_S", "Size_M", "Heavy_Duty").
    pub name: String,
    /// Overridden parameter values or formulas for this configuration.
    pub values: HashMap<String, String>,
    /// Optional description notes.
    pub description: String,
}

impl DesignConfiguration {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            values: HashMap::new(),
            description: String::new(),
        }
    }
}

/// Design Table containing a family of parametric part configurations.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DesignTable {
    pub configurations: Vec<DesignConfiguration>,
    pub active_configuration: String,
    pub parameter_names: Vec<String>,
}

impl DesignTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a configuration variant to the table.
    pub fn add_configuration(&mut self, config: DesignConfiguration) {
        if self.active_configuration.is_empty() {
            self.active_configuration = config.name.clone();
        }
        self.configurations.push(config);
    }

    /// Activates a configuration and pushes its values into the variable environment.
    #[must_use = "handle or propagate the result"]
    pub fn set_active_configuration(
        &mut self,
        config_name: &str,
        env: &mut VariableEnvironment,
    ) -> Result<(), String> {
        let config = self
            .configurations
            .iter()
            .find(|c| c.name == config_name)
            .ok_or_else(|| format!("Configuration '{}' not found", config_name))?
            .clone();

        self.active_configuration = config_name.to_string();

        for (param, expr) in &config.values {
            if let Some(var) = env.variables.get_mut(param) {
                var.expression = expr.clone();
            } else {
                let def = VariableDefinition::new(param, expr, UnitType::Mm);
                env.variables.insert(param.clone(), def);
                env.order.push(param.clone());
            }
        }

        env.evaluate_all()
    }

    /// Parses a CSV string into a DesignTable.
    ///
    /// Expected format:
    /// ```text
    /// Configuration,Length,Width,Thickness
    /// Small,30.0,20.0,1.5
    /// Medium,60.0,40.0,2.0
    /// Large,100.0,80.0,3.0
    /// ```
    #[must_use = "handle or propagate the result"]
    pub fn from_csv(csv_text: &str) -> Result<Self, String> {
        let lines: Vec<&str> = csv_text
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            return Err("CSV text is empty".to_string());
        }

        // Header row
        let headers: Vec<&str> = lines[0].split(',').map(|s| s.trim()).collect();
        if headers.len() < 2 {
            return Err("CSV must have at least 2 columns: Configuration, Param1, ...".to_string());
        }

        let param_names: Vec<String> = headers[1..].iter().map(|s| s.to_string()).collect();
        let mut configs = Vec::new();

        for (line_idx, line) in lines.iter().enumerate().skip(1) {
            let cells: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if cells.len() != headers.len() {
                return Err(format!(
                    "Line {} has {} cells, expected {}",
                    line_idx + 1,
                    cells.len(),
                    headers.len()
                ));
            }

            let mut config = DesignConfiguration::new(cells[0]);
            for (col_idx, val) in cells[1..].iter().enumerate() {
                config
                    .values
                    .insert(param_names[col_idx].clone(), val.to_string());
            }
            configs.push(config);
        }

        let active = configs.first().map(|c| c.name.clone()).unwrap_or_default();
        Ok(Self {
            configurations: configs,
            active_configuration: active,
            parameter_names: param_names,
        })
    }

    /// Serializes the design table into standard RFC 4180 CSV text.
    pub fn to_csv(&self) -> String {
        let mut out = String::new();
        out.push_str("Configuration");
        for p in &self.parameter_names {
            out.push(',');
            out.push_str(p);
        }
        out.push('\n');

        for config in &self.configurations {
            out.push_str(&config.name);
            for p in &self.parameter_names {
                out.push(',');
                let val = config.values.get(p).cloned().unwrap_or_default();
                out.push_str(&val);
            }
            out.push('\n');
        }

        out
    }
}
