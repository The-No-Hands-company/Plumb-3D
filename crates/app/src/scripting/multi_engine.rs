use super::engine::{execute_script, ScriptExecutionOutput};

/// Supported scripting languages in Plumb 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScriptLanguage {
    #[default]
    Rhai,
    Python,
    Lua,
}

impl ScriptLanguage {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ScriptLanguage::Rhai => "Rhai (Native Rust)",
            ScriptLanguage::Python => "Python 3 (DCC Bridge -> Rhai AST)",
            ScriptLanguage::Lua => "Lua (Embedded -> Rhai AST)",
        }
    }
}

/// Dispatches script execution to the appropriate runtime engine.
pub fn execute_multi_script(
    script: &str,
    lang: ScriptLanguage,
) -> Result<ScriptExecutionOutput, String> {
    match lang {
        ScriptLanguage::Rhai => execute_script(script),
        ScriptLanguage::Python => execute_python_script(script),
        ScriptLanguage::Lua => execute_lua_script(script),
    }
}

/// Compiles Python-style DCC scripts into Rhai AST and executes them in the sandboxed Rhai VM.
pub fn execute_python_script(script: &str) -> Result<ScriptExecutionOutput, String> {
    let rhai_src = transpile_python_to_rhai(script);
    let mut out = execute_script(&rhai_src)?;
    out.logs
        .insert(0, "Python -> Rhai AST sandbox runtime initialized.".to_string());
    Ok(out)
}

/// Compiles Lua-style DCC scripts into Rhai AST and executes them in the sandboxed Rhai VM.
pub fn execute_lua_script(script: &str) -> Result<ScriptExecutionOutput, String> {
    let rhai_src = transpile_lua_to_rhai(script);
    let mut out = execute_script(&rhai_src)?;
    out.logs
        .insert(0, "Lua -> Rhai AST sandbox runtime initialized.".to_string());
    Ok(out)
}

fn transpile_python_to_rhai(script: &str) -> String {
    let mut rhai = String::with_capacity(script.len() + 64);
    let mut declared: Vec<String> = Vec::new();
    let mut indent_stack: Vec<usize> = vec![0];

    for raw_line in script.lines() {
        let indent = raw_line.len() - raw_line.trim_start().len();
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(comment) = trimmed.strip_prefix('#') {
            rhai.push_str("//");
            rhai.push_str(comment);
            rhai.push('\n');
            continue;
        }
        while indent_stack.len() > 1 && indent < *indent_stack.last().unwrap_or(&0) {
            indent_stack.pop();
            rhai.push_str("}\n");
        }
        let line = rewrite_common_dcc_calls(trimmed)
            .replace("True", "true")
            .replace("False", "false")
            .replace("None", "()");

        if let Some(hdr) = line.strip_suffix(':') {
            let hdr = hdr.trim();
            if let Some(rest) = hdr.strip_prefix("def ") {
                rhai.push_str("fn ");
                rhai.push_str(rest);
                rhai.push_str(" {\n");
            } else if let Some(rest) = hdr.strip_prefix("elif ") {
                rhai.push_str("} else if ");
                rhai.push_str(rest);
                rhai.push_str(" {\n");
            } else if hdr == "else" {
                rhai.push_str("} else {\n");
            } else {
                rhai.push_str(hdr);
                rhai.push_str(" {\n");
            }
            indent_stack.push(indent + 1);
            continue;
        }

        emit_statement_with_let(&line, &mut declared, &mut rhai);
    }
    while indent_stack.len() > 1 {
        indent_stack.pop();
        rhai.push_str("}\n");
    }
    rhai
}

fn transpile_lua_to_rhai(script: &str) -> String {
    let mut rhai = String::with_capacity(script.len() + 64);
    let mut declared: Vec<String> = Vec::new();

    for raw_line in script.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(comment) = trimmed.strip_prefix("--") {
            rhai.push_str("//");
            rhai.push_str(comment);
            rhai.push('\n');
            continue;
        }
        let line = rewrite_common_dcc_calls(trimmed).replace("nil", "()");
        if line == "end" {
            rhai.push_str("}\n");
            continue;
        }
        if line == "else" {
            rhai.push_str("} else {\n");
            continue;
        }
        if let Some(cond) = line.strip_prefix("if ").and_then(|s| s.strip_suffix(" then")) {
            rhai.push_str("if ");
            rhai.push_str(cond);
            rhai.push_str(" {\n");
            continue;
        }
        if let Some(rest) = line.strip_prefix("local ") {
            let stmt = rest.trim();
            if let Some((lhs, _)) = stmt.split_once('=') {
                declared.push(lhs.trim().to_string());
            }
            rhai.push_str("let ");
            rhai.push_str(stmt);
            rhai.push_str(";\n");
            continue;
        }
        emit_statement_with_let(&line, &mut declared, &mut rhai);
    }
    rhai
}

fn rewrite_common_dcc_calls(line: &str) -> String {
    line.replace("plumb.", "")
}

fn emit_statement_with_let(line: &str, declared: &mut Vec<String>, out: &mut String) {
    if let Some((lhs, rhs)) = line.split_once('=') {
        let lhs_trim = lhs.trim();
        if !lhs_trim.contains(' ')
            && !lhs_trim.ends_with(['!', '<', '>', '=', '+', '-', '*', '/'])
            && !rhs.starts_with('=')
            && !declared.iter().any(|v| v == lhs_trim)
        {
            declared.push(lhs_trim.to_string());
            out.push_str("let ");
        }
    }
    out.push_str(line);
    if !line.ends_with(';') && !line.ends_with('{') && !line.ends_with('}') {
        out.push(';');
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_script_execution() {
        let script = r#"
# Python 3D Modeling Script
box = plumb.create_cube(2.0)
plumb.add_mesh("PyCube", box)
print("Python execution success")
"#;
        let out = execute_multi_script(script, ScriptLanguage::Python).expect("Python execution");
        assert_eq!(out.meshes_to_add.len(), 1);
        assert_eq!(out.meshes_to_add[0].0, "PyCube");
        assert!(out
            .logs
            .iter()
            .any(|l| l.contains("Python execution success")));
    }

    #[test]
    fn test_lua_script_execution() {
        let script = r#"
-- Lua 3D Modeling Script
local box = plumb.create_cube(3.0)
plumb.add_mesh("LuaCube", box)
print("Lua execution success")
"#;
        let out = execute_multi_script(script, ScriptLanguage::Lua).expect("Lua execution");
        assert_eq!(out.meshes_to_add.len(), 1);
        assert_eq!(out.meshes_to_add[0].0, "LuaCube");
        assert!(out.logs.iter().any(|l| l.contains("Lua execution success")));
    }

    #[test]
    fn test_python_control_flow_and_arithmetic_transpiles_to_rhai() {
        let script = r#"
size = 1.0 + 1.5
if size > 2.0:
    m = plumb.create_cube(size)
    plumb.add_mesh("CondCube", m)
"#;
        let out = execute_multi_script(script, ScriptLanguage::Python).expect("Python branch");
        assert_eq!(out.meshes_to_add.len(), 1);
        assert_eq!(out.meshes_to_add[0].0, "CondCube");
    }
}
