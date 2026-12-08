use geo_kernel::io::{write_bytes_atomic, write_str_atomic};
use geo_kernel::Mesh;
use std::path::Path;
use std::process::ExitCode;

fn print_usage() {
    eprintln!("plumb-cli — Headless Code-CAD & CI Pipeline Tool");
    eprintln!("Usage:");
    eprintln!("  plumb-cli info <mesh.(obj|stl|ply|step)>");
    eprintln!("  plumb-cli check <mesh.(obj|stl|ply|step)>");
    eprintln!("  plumb-cli convert <input> <output.(obj|stl|step)>");
}

fn load_mesh(path: &Path) -> Result<Mesh, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    match ext.as_str() {
        "obj" => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("Read error: {e}"))?;
            Mesh::from_obj(&text).map_err(|e| format!("OBJ load error: {e}"))
        }
        "stl" => {
            let bytes = std::fs::read(path).map_err(|e| format!("Read error: {e}"))?;
            Mesh::from_stl(&bytes).map_err(|e| format!("STL load error: {e}"))
        }
        "ply" => {
            let bytes = std::fs::read(path).map_err(|e| format!("Read error: {e}"))?;
            Mesh::from_ply(&bytes).map_err(|e| format!("PLY load error: {e}"))
        }
        "step" | "stp" => Mesh::from_step_file(path).map_err(|e| format!("STEP load error: {e}")),
        _ => Err(format!("Unsupported input extension: .{ext}")),
    }
}

fn save_mesh(mesh: &Mesh, path: &Path) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    match ext.as_str() {
        "obj" => write_str_atomic(path, &mesh.to_obj("PlumbMesh"))
            .map_err(|e| format!("OBJ export error: {e}")),
        "stl" => write_bytes_atomic(path, &mesh.to_stl_binary())
            .map_err(|e| format!("STL export error: {e}")),
        "step" | "stp" => mesh
            .export_step_file(path)
            .map_err(|e| format!("STEP export error: {e}")),
        _ => Err(format!("Unsupported output extension: .{ext}")),
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.get(1).map(String::as_str) else {
        print_usage();
        return Err("Missing subcommand".to_string());
    };

    match cmd {
        "info" => {
            let path = args.get(2).ok_or("Missing <mesh> path")?;
            let mesh = load_mesh(Path::new(path))?;
            let report = mesh.compute_certified_mass_properties();
            println!(
                "vertices={} edges={} faces={} watertight={} volume={:.6} area={:.6}",
                mesh.vertex_count(),
                mesh.edge_count(),
                mesh.face_count(),
                report.is_watertight,
                report.signed_volume,
                report.surface_area
            );
            Ok(())
        }
        "check" => {
            let path = args.get(2).ok_or("Missing <mesh> path")?;
            let mesh = load_mesh(Path::new(path))?;
            mesh.verify_invariants()
                .map_err(|e| format!("Invariant violation: {e:?}"))?;
            let report = mesh.compute_certified_mass_properties();
            if !report.is_watertight {
                return Err("Mesh is not watertight (boundary edges detected)".to_string());
            }
            println!(
                "PASS: {} vertices, {} faces, watertight=true",
                mesh.vertex_count(),
                mesh.face_count()
            );
            Ok(())
        }
        "convert" => {
            let in_path = args.get(2).ok_or("Missing <input> path")?;
            let out_path = args.get(3).ok_or("Missing <output> path")?;
            let mesh = load_mesh(Path::new(in_path))?;
            save_mesh(&mesh, Path::new(out_path))?;
            println!("Converted {in_path} -> {out_path}");
            Ok(())
        }
        "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown subcommand: {other}"))
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_when_help_flag_should_succeed() {
        let args = vec!["plumb-cli".to_string(), "--help".to_string()];
        assert!(run(&args).is_ok());
    }
}
