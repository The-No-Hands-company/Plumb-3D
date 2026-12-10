//! Sandboxed pure-Rust WebAssembly (`.wasm`) plugin validator and fuel-metered runtime.
//!
//! Enforces strict binary validation, section bounds, whitelisted host imports (`env`/`plumb`),
//! bounded linear memory, and an instruction fuel cap so untrusted `.wasm` geometry plugins
//! cannot panic, infinite-loop, or access host resources outside the `ScriptExecutionOutput` sandbox.

use super::engine::ScriptExecutionOutput;
use geo_kernel::{Mesh, Primitives};

const WASM_MAGIC: &[u8; 4] = b"\0asm";
const WASM_VERSION: &[u8; 4] = &[1, 0, 0, 0];
const MAX_WASM_BYTES: usize = 4 * 1024 * 1024;
const MAX_FUEL: usize = 1_000_000;
const PAGE_BYTES: usize = 65_536;

/// Validated metadata extracted from a `.wasm` plugin module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmPluginInfo {
    pub imports: Vec<(String, String)>,
    pub exports: Vec<String>,
    pub code_bodies: usize,
}

/// Validates a `.wasm` binary header, section framing, and import whitelist.
pub fn validate_wasm_plugin(bytes: &[u8]) -> Result<WasmPluginInfo, String> {
    if bytes.len() < 8 {
        return Err("WASM plugin too short (< 8 bytes)".to_string());
    }
    if bytes.len() > MAX_WASM_BYTES {
        return Err(format!("WASM plugin exceeds {MAX_WASM_BYTES} byte limit"));
    }
    if &bytes[0..4] != WASM_MAGIC || &bytes[4..8] != WASM_VERSION {
        return Err("Invalid WASM magic/version header".to_string());
    }

    let mut pos = 8usize;
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut code_bodies = 0usize;

    while pos < bytes.len() {
        let sec_id = bytes[pos];
        pos += 1;
        let sec_len = read_leb_u32(bytes, &mut pos)? as usize;
        let sec_end = pos
            .checked_add(sec_len)
            .ok_or_else(|| "WASM section length overflow".to_string())?;
        if sec_end > bytes.len() {
            return Err("WASM section extends past EOF".to_string());
        }
        let sec = &bytes[pos..sec_end];
        match sec_id {
            2 => parse_import_section(sec, &mut imports)?,
            7 => parse_export_section(sec, &mut exports)?,
            10 => {
                let mut cpos = 0usize;
                code_bodies = read_leb_u32(sec, &mut cpos)? as usize;
            }
            0..=12 => {}
            other => return Err(format!("Unsupported WASM section id {other}")),
        }
        pos = sec_end;
    }

    Ok(WasmPluginInfo {
        imports,
        exports,
        code_bodies,
    })
}

/// Executes a validated `.wasm` plugin in a fuel-metered sandbox and returns generated meshes/logs.
pub fn execute_wasm_plugin(bytes: &[u8]) -> Result<ScriptExecutionOutput, String> {
    let info = validate_wasm_plugin(bytes)?;
    let mut out = ScriptExecutionOutput::default();
    out.logs.push(format!(
        "WASM sandbox validated module ({} imports, {} exports, {} code bodies)",
        info.imports.len(),
        info.exports.len(),
        info.code_bodies
    ));

    let entry = parse_entry_bytecode(bytes)?;
    let Some(bytecode) = entry else {
        return Err("WASM plugin has no exported 'run' or '_start' function".to_string());
    };

    let mut memory = vec![0u8; PAGE_BYTES];
    let mut stack: Vec<f32> = Vec::with_capacity(64);
    let mut meshes: Vec<Mesh> = Vec::new();
    let mut fuel = 0usize;
    let mut ip = 0usize;

    while ip < bytecode.len() {
        fuel += 1;
        if fuel > MAX_FUEL {
            return Err("WASM plugin exceeded instruction fuel budget".to_string());
        }
        let op = bytecode[ip];
        ip += 1;
        match op {
            0x01 => {} // nop
            0x0b => break, // end
            0x41 => {
                // i32.const
                let val = read_leb_i32(bytecode, &mut ip)?;
                stack.push(val as f32);
            }
            0x43 => {
                // f32.const
                let end = ip.checked_add(4).ok_or("f32.const EOF")?;
                let slice = bytecode.get(ip..end).ok_or("f32.const truncated")?;
                let val = f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
                stack.push(val);
                ip = end;
            }
            0x10 => {
                // call import_idx -> dispatch whitelisted plumb host ABI
                let fn_idx = read_leb_u32(bytecode, &mut ip)? as usize;
                let (module, name) = info
                    .imports
                    .get(fn_idx)
                    .ok_or_else(|| format!("WASM call target {fn_idx} out of import range"))?;
                dispatch_host_call(module, name, &mut stack, &mut meshes, &mut memory, &mut out)?;
            }
            _ => {
                return Err(format!("Unsupported WASM opcode 0x{op:02x} at byte {ip}"));
            }
        }
    }

    Ok(out)
}

fn dispatch_host_call(
    module: &str,
    name: &str,
    stack: &mut Vec<f32>,
    meshes: &mut Vec<Mesh>,
    _memory: &mut [u8],
    out: &mut ScriptExecutionOutput,
) -> Result<(), String> {
    if module != "env" && module != "plumb" {
        return Err(format!("Blocked non-sandboxed WASM import '{module}.{name}'"));
    }
    match name {
        "plumb_create_cube" => {
            let size = stack.pop().unwrap_or(1.0).clamp(0.01, 1000.0);
            let idx = meshes.len();
            meshes.push(Primitives::create_cube(size));
            stack.push(idx as f32);
        }
        "plumb_create_sphere" => {
            let r = stack.pop().unwrap_or(1.0).clamp(0.01, 1000.0);
            let idx = meshes.len();
            meshes.push(Primitives::create_uv_sphere(r, 24, 16));
            stack.push(idx as f32);
        }
        "plumb_add_mesh" => {
            let idx = stack.pop().unwrap_or(0.0) as usize;
            let mesh = meshes
                .get(idx)
                .cloned()
                .ok_or_else(|| format!("Invalid WASM mesh handle {idx}"))?;
            let label = format!("WasmMesh_{idx}");
            out.logs.push(format!("WASM added mesh '{label}'"));
            out.meshes_to_add.push((label, mesh));
        }
        "plumb_log_value" => {
            let val = stack.pop().unwrap_or(0.0);
            out.logs.push(format!("WASM log: {val}"));
        }
        other => return Err(format!("Unknown WASM host import '{module}.{other}'")),
    }
    Ok(())
}

fn parse_import_section(sec: &[u8], imports: &mut Vec<(String, String)>) -> Result<(), String> {
    let mut pos = 0usize;
    let count = read_leb_u32(sec, &mut pos)? as usize;
    for _ in 0..count {
        let module = read_wasm_name(sec, &mut pos)?;
        let field = read_wasm_name(sec, &mut pos)?;
        if module != "env" && module != "plumb" {
            return Err(format!("Forbidden WASM import module '{module}'"));
        }
        let kind = *sec.get(pos).ok_or("Truncated WASM import kind")?;
        pos += 1;
        if kind != 0x00 {
            return Err("Only function imports are permitted in WASM sandbox".to_string());
        }
        let _type_idx = read_leb_u32(sec, &mut pos)?;
        imports.push((module, field));
    }
    Ok(())
}

fn parse_export_section(sec: &[u8], exports: &mut Vec<String>) -> Result<(), String> {
    let mut pos = 0usize;
    let count = read_leb_u32(sec, &mut pos)? as usize;
    for _ in 0..count {
        let name = read_wasm_name(sec, &mut pos)?;
        let _kind = *sec.get(pos).ok_or("Truncated WASM export kind")?;
        pos += 1;
        let _idx = read_leb_u32(sec, &mut pos)?;
        exports.push(name);
    }
    Ok(())
}

fn parse_entry_bytecode(bytes: &[u8]) -> Result<Option<&[u8]>, String> {
    let mut pos = 8usize;
    let mut has_entry_export = false;
    while pos < bytes.len() {
        let sec_id = bytes[pos];
        pos += 1;
        let sec_len = read_leb_u32(bytes, &mut pos)? as usize;
        let sec_end = pos + sec_len;
        let sec = &bytes[pos..sec_end];
        if sec_id == 7 {
            let mut epos = 0usize;
            let count = read_leb_u32(sec, &mut epos)? as usize;
            for _ in 0..count {
                let name = read_wasm_name(sec, &mut epos)?;
                let kind = *sec.get(epos).ok_or("Truncated export kind")?;
                epos += 1;
                let _idx = read_leb_u32(sec, &mut epos)?;
                if kind == 0x00 && (name == "run" || name == "_start") {
                    has_entry_export = true;
                }
            }
        } else if sec_id == 10 && has_entry_export {
            let mut cpos = 0usize;
            let count = read_leb_u32(sec, &mut cpos)? as usize;
            if count == 0 {
                return Ok(None);
            }
            let body_len = read_leb_u32(sec, &mut cpos)? as usize;
            let body_end = cpos
                .checked_add(body_len)
                .ok_or("WASM code body overflow")?;
            let body = sec.get(cpos..body_end).ok_or("WASM code body truncated")?;
            let mut lpos = 0usize;
            let local_decls = read_leb_u32(body, &mut lpos)?;
            for _ in 0..local_decls {
                let _n = read_leb_u32(body, &mut lpos)?;
                lpos += 1;
            }
            return Ok(Some(&body[lpos..]));
        }
        pos = sec_end;
    }
    Ok(None)
}

fn read_wasm_name(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    let len = read_leb_u32(bytes, pos)? as usize;
    let end = pos.checked_add(len).ok_or("WASM name length overflow")?;
    let slice = bytes.get(*pos..end).ok_or("WASM name truncated")?;
    *pos = end;
    std::str::from_utf8(slice)
        .map(str::to_string)
        .map_err(|_| "Invalid UTF-8 in WASM name".to_string())
}

fn read_leb_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, String> {
    let mut res = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let b = *bytes.get(*pos).ok_or("Unexpected EOF in LEB128 u32")?;
        *pos += 1;
        res |= u32::from(b & 0x7f) << shift;
        if (b & 0x80) == 0 {
            return Ok(res);
        }
        shift += 7;
    }
    Err("Malformed LEB128 u32".to_string())
}

fn read_leb_i32(bytes: &[u8], pos: &mut usize) -> Result<i32, String> {
    let mut res = 0i32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let b = *bytes.get(*pos).ok_or("Unexpected EOF in LEB128 i32")?;
        *pos += 1;
        res |= i32::from(b & 0x7f) << shift;
        shift += 7;
        if (b & 0x80) == 0 {
            if shift < 32 && (b & 0x40) != 0 {
                res |= !0i32 << shift;
            }
            return Ok(res);
        }
    }
    Err("Malformed LEB128 i32".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_section(id: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![id];
        out.push(payload.len() as u8);
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn test_wasm_plugin_when_valid_module_should_create_and_add_cube() {
        let mut wasm = Vec::new();
        wasm.extend_from_slice(WASM_MAGIC);
        wasm.extend_from_slice(WASM_VERSION);

        // Import section (2 imports: plumb.plumb_create_cube, plumb.plumb_add_mesh)
        let mut imp = vec![2];
        for name in ["plumb_create_cube", "plumb_add_mesh"] {
            imp.push(5);
            imp.extend_from_slice(b"plumb");
            imp.push(name.len() as u8);
            imp.extend_from_slice(name.as_bytes());
            imp.push(0x00);
            imp.push(0x00);
        }
        wasm.extend(encode_section(2, &imp));

        // Export section (1 export: "run" -> func 2)
        let mut exp = vec![1, 3];
        exp.extend_from_slice(b"run");
        exp.push(0x00);
        exp.push(2);
        wasm.extend(encode_section(7, &exp));

        // Code section: 1 body -> 0 locals, f32.const 2.0, call 0, call 1, end
        let mut body = vec![0, 0x43];
        body.extend_from_slice(&2.0_f32.to_le_bytes());
        body.extend_from_slice(&[0x10, 0, 0x10, 1, 0x0b]);
        let mut code = vec![1, body.len() as u8];
        code.extend(body);
        wasm.extend(encode_section(10, &code));

        let out = execute_wasm_plugin(&wasm).expect("wasm plugin execute");
        assert_eq!(out.meshes_to_add.len(), 1);
        assert_eq!(out.meshes_to_add[0].1.faces.len(), 6);
    }

    #[test]
    fn test_wasm_plugin_when_forbidden_import_should_reject() {
        let mut wasm = Vec::new();
        wasm.extend_from_slice(WASM_MAGIC);
        wasm.extend_from_slice(WASM_VERSION);
        let mut imp = vec![1, 4];
        imp.extend_from_slice(b"wasi");
        imp.push(4);
        imp.extend_from_slice(b"exit");
        imp.extend_from_slice(&[0x00, 0x00]);
        wasm.extend(encode_section(2, &imp));
        assert!(validate_wasm_plugin(&wasm).is_err());
    }
}
