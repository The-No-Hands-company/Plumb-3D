mod api_cmd;
mod bake_cmd;
mod cad_cmd;
mod mod_cmd;
mod nodes_cmd;
mod paint_cmd;
mod render_cmd;
mod rhai_std;
mod script_cmd;

use geo_kernel::io::{write_bytes_atomic, write_str_atomic};
use geo_kernel::Mesh;
use std::path::Path;
use std::process::ExitCode;

fn print_usage() {
    eprintln!("plumb-cli — Headless Code-CAD & Asset Pipeline Tool");
    eprintln!("Usage:");
    eprintln!("  plumb-cli info <mesh.(glb|plmb|obj|stl|ply|step)>");
    eprintln!("  plumb-cli check <mesh.(glb|plmb|obj|stl|ply|step)>");
    eprintln!("  plumb-cli convert <input> <output.(glb|obj|stl|step)>");
    eprintln!("  plumb-cli render <mesh> [--views 8] [--samples 16] [--size 320] --out <sheet.png>");
    eprintln!("  plumb-cli lod <input> <out_prefix> [--levels 3]");
    eprintln!("  plumb-cli paint --in <prop> [--material oak|iron|stone|moss|gold|plaster|file.pmat] [--size 1024] [--bake] --out <dir>");
    eprintln!("  plumb-cli bake --in <low> [--high <high>] [--size 1024] --out <prefix>");
    eprintln!("  plumb-cli cad --part <gear|bolt|nut|flange|bracket> [--teeth N] [--radius R] [--height H] --out <file>");
    eprintln!("  plumb-cli script <art.rhai> [--render <sheet.png>] --out <prop.(glb|obj|stl)>");
    eprintln!("  plumb-cli mod <in> [--bevel w] [--subd n] [--uv smart|box] [--remesh voxel] [--decimate ratio] [--ground] --out <out>");
    eprintln!("  plumb-cli nodes <graph.json> --out <prop.(glb|obj|stl)>");
    eprintln!("  plumb-cli api [--json]");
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
        "glb" => {
            let bytes = std::fs::read(path).map_err(|e| format!("Read error: {e}"))?;
            Mesh::from_glb(&bytes).map_err(|e| format!("GLB load error: {e}"))
        }
        "plmb" => {
            let bytes = std::fs::read(path).map_err(|e| format!("Read error: {e}"))?;
            Mesh::from_plmb(&bytes)
                .map(|(m, _)| m)
                .map_err(|e| format!("PLMB load error: {e}"))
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
        "glb" => write_bytes_atomic(path, &mesh.to_glb("PlumbMesh"))
            .map_err(|e| format!("GLB export error: {e}")),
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
        "render" => {
            let in_path = args.get(2).ok_or("Missing <mesh> path")?;
            let mut views = 8_usize;
            let mut samples = 16_u32;
            let mut size = 320_u32;
            let mut out_path: Option<String> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--views" => {
                        i += 1;
                        views = args
                            .get(i)
                            .ok_or("Missing value for --views")?
                            .parse()
                            .map_err(|_| "Invalid --views integer")?;
                    }
                    "--samples" => {
                        i += 1;
                        samples = args
                            .get(i)
                            .ok_or("Missing value for --samples")?
                            .parse()
                            .map_err(|_| "Invalid --samples integer")?;
                    }
                    "--size" => {
                        i += 1;
                        size = args
                            .get(i)
                            .ok_or("Missing value for --size")?
                            .parse()
                            .map_err(|_| "Invalid --size integer")?;
                    }
                    "--out" | "-o" => {
                        i += 1;
                        out_path = Some(args.get(i).ok_or("Missing value for --out")?.clone());
                    }
                    other => return Err(format!("Unknown render flag: {other}")),
                }
                i += 1;
            }
            let out = out_path.ok_or("Missing --out <sheet.png>")?;
            let mesh = load_mesh(Path::new(in_path))?;
            render_cmd::render_contact_sheet(&mesh, Path::new(&out), views, size, samples)?;
            println!("Rendered {views}-view contact sheet -> {out}");
            Ok(())
        }
        "lod" => {
            let in_path = args.get(2).ok_or("Missing <input> path")?;
            let prefix = args.get(3).ok_or("Missing <out_prefix>")?;
            let mut levels = 3_usize;
            if args.get(4).map(String::as_str) == Some("--levels") {
                levels = args
                    .get(5)
                    .ok_or("Missing value for --levels")?
                    .parse()
                    .map_err(|_| "Invalid --levels integer")?;
            }
            let base = load_mesh(Path::new(in_path))?;
            let ratios = [1.0_f32, 0.5, 0.25, 0.125];
            for (lvl, &ratio) in ratios.iter().take(levels.clamp(1, 4)).enumerate() {
                let lod_mesh = if (ratio - 1.0).abs() < 1e-6 {
                    base.clone()
                } else {
                    base.decimate(ratio)
                        .map_err(|e| format!("LOD{lvl} decimate error: {e}"))?
                };
                let out_file = format!("{prefix}_LOD{lvl}.glb");
                save_mesh(&lod_mesh, Path::new(&out_file))?;
                println!(
                    "LOD{lvl}: {} faces -> {out_file}",
                    lod_mesh.face_count()
                );
            }
            Ok(())
        }
        "paint" => {
            let mut input: Option<String> = None;
            let mut material = "oak".to_string();
            let mut size = 1024_usize;
            let mut bake = false;
            let mut out_dir: Option<String> = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--in" => {
                        i += 1;
                        input = Some(args.get(i).ok_or("Missing value for --in")?.clone());
                    }
                    "--material" => {
                        i += 1;
                        material = args.get(i).ok_or("Missing value for --material")?.clone();
                    }
                    "--size" => {
                        i += 1;
                        size = args
                            .get(i)
                            .ok_or("Missing value for --size")?
                            .parse()
                            .map_err(|_| "Invalid --size integer")?;
                    }
                    "--bake" => bake = true,
                    "--out" | "-o" => {
                        i += 1;
                        out_dir = Some(args.get(i).ok_or("Missing value for --out")?.clone());
                    }
                    other => return Err(format!("Unknown paint flag: {other}")),
                }
                i += 1;
            }
            let in_path = input.ok_or("Missing --in <prop>")?;
            let out = out_dir.ok_or("Missing --out <dir>")?;
            let mesh = load_mesh(Path::new(&in_path))?;
            paint_cmd::run_paint_batch(
                &mesh,
                &paint_cmd::PaintBatchOptions {
                    input: in_path,
                    material,
                    size,
                    bake,
                    out_dir: out,
                },
            )
        }
        "script" => {
            let script_path = args.get(2).ok_or("Missing <art.rhai> path")?;
            let mut out_path: Option<String> = None;
            let mut render_path: Option<String> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" | "-o" => {
                        i += 1;
                        out_path = Some(args.get(i).ok_or("Missing value for --out")?.clone());
                    }
                    "--render" => {
                        i += 1;
                        render_path = Some(args.get(i).ok_or("Missing value for --render")?.clone());
                    }
                    other => return Err(format!("Unknown script flag: {other}")),
                }
                i += 1;
            }
            let out = out_path.ok_or("Missing --out <prop>")?;
            let src = std::fs::read_to_string(script_path)
                .map_err(|e| format!("Read script failed: {e}"))?;
            let mesh = script_cmd::evaluate_art_script(&src)?;
            save_mesh(&mesh, Path::new(&out))?;
            if let Some(sheet) = render_path {
                render_cmd::render_contact_sheet(&mesh, Path::new(&sheet), 6, 320, 12)?;
            }
            println!(
                "PASS: script {script_path} -> {out} ({} verts, {} faces)",
                mesh.vertex_count(),
                mesh.face_count()
            );
            Ok(())
        }
        "mod" => {
            let in_path = args.get(2).ok_or("Missing <input> path")?;
            let mut opts = mod_cmd::ModOptions {
                bevel_segments: 1,
                ..Default::default()
            };
            let mut out_path: Option<String> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--bevel" => {
                        i += 1;
                        let w: f32 = args
                            .get(i)
                            .ok_or("Missing value for --bevel")?
                            .parse()
                            .map_err(|_| "Invalid --bevel float")?;
                        opts.bevel_width = Some(w);
                    }
                    "--subd" => {
                        i += 1;
                        opts.subd_levels = args
                            .get(i)
                            .ok_or("Missing value for --subd")?
                            .parse()
                            .map_err(|_| "Invalid --subd integer")?;
                    }
                    "--remesh" => {
                        i += 1;
                        let v: f32 = args
                            .get(i)
                            .ok_or("Missing value for --remesh")?
                            .parse()
                            .map_err(|_| "Invalid --remesh float")?;
                        opts.voxel_remesh = Some(v);
                    }
                    "--decimate" => {
                        i += 1;
                        let r: f32 = args
                            .get(i)
                            .ok_or("Missing value for --decimate")?
                            .parse()
                            .map_err(|_| "Invalid --decimate float")?;
                        opts.decimate_ratio = Some(r);
                    }
                    "--uv" => {
                        i += 1;
                        let mode = args.get(i).ok_or("Missing value for --uv")?;
                        opts.uv_mode = match mode.to_ascii_lowercase().as_str() {
                            "smart" => Some(mod_cmd::UvMode::Smart),
                            "box" => Some(mod_cmd::UvMode::Box),
                            _ => return Err(format!("Unknown --uv mode: {mode}")),
                        };
                    }
                    "--ground" => opts.ground_y0 = true,
                    "--out" | "-o" => {
                        i += 1;
                        out_path = Some(args.get(i).ok_or("Missing value for --out")?.clone());
                    }
                    other => return Err(format!("Unknown mod flag: {other}")),
                }
                i += 1;
            }
            let out = out_path.ok_or("Missing --out <mesh>")?;
            let mesh = load_mesh(Path::new(in_path))?;
            let modified = mod_cmd::apply_mod_pipeline(&mesh, &opts)?;
            save_mesh(&modified, Path::new(&out))?;
            println!(
                "PASS: mod {in_path} -> {out} ({} verts, {} faces)",
                modified.vertex_count(),
                modified.face_count()
            );
            Ok(())
        }
        "nodes" => {
            let graph_path = args.get(2).ok_or("Missing <graph.json> path")?;
            let mut out_path: Option<String> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" | "-o" => {
                        i += 1;
                        out_path = Some(args.get(i).ok_or("Missing value for --out")?.clone());
                    }
                    other => return Err(format!("Unknown nodes flag: {other}")),
                }
                i += 1;
            }
            let out = out_path.ok_or("Missing --out <mesh>")?;
            let json_str = std::fs::read_to_string(graph_path)
                .map_err(|e| format!("Read graph failed: {e}"))?;
            let mesh = nodes_cmd::evaluate_nodes_json(&json_str)?;
            save_mesh(&mesh, Path::new(&out))?;
            println!(
                "PASS: nodes {graph_path} -> {out} ({} verts, {} faces)",
                mesh.vertex_count(),
                mesh.face_count()
            );
            Ok(())
        }
        "api" => {
            let _ = api_cmd::run_api(&args[2..]);
            Ok(())
        }
        "bake" => {
            if bake_cmd::run_bake(&args[2..]) == ExitCode::SUCCESS {
                Ok(())
            } else {
                Err("bake command failed".to_string())
            }
        }
        "cad" => {
            if cad_cmd::run_cad(&args[2..]) == ExitCode::SUCCESS {
                Ok(())
            } else {
                Err("cad command failed".to_string())
            }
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
