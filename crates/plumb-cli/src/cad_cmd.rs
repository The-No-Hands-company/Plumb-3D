//! Headless parametric CAD part generator (`plumb-cli cad --part <type> ... --out <file>`).

use geo_kernel::primitives::create_cube;
use geo_kernel::Mesh;
use std::path::Path;
use std::process::ExitCode;

pub fn run_cad(args: &[String]) -> ExitCode {
    let mut part = "gear".to_string();
    let mut out_path: Option<String> = None;
    let mut teeth: u32 = 20;
    let mut radius: f32 = 0.5;
    let mut height: f32 = 0.4;
    let mut holes: u32 = 6;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--part" if i + 1 < args.len() => {
                part = args[i + 1].to_ascii_lowercase();
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--teeth" if i + 1 < args.len() => {
                teeth = args[i + 1].parse().unwrap_or(20).clamp(6, 120);
                i += 2;
            }
            "--radius" if i + 1 < args.len() => {
                radius = args[i + 1].parse::<f32>().unwrap_or(0.5).clamp(0.05, 50.0);
                i += 2;
            }
            "--height" if i + 1 < args.len() => {
                height = args[i + 1].parse::<f32>().unwrap_or(0.4).clamp(0.02, 50.0);
                i += 2;
            }
            "--holes" if i + 1 < args.len() => {
                holes = args[i + 1].parse().unwrap_or(6).clamp(2, 32);
                i += 2;
            }
            _ => i += 1,
        }
    }

    let Some(out_p) = out_path else {
        eprintln!("Usage: plumb-cli cad --part <gear|bolt|nut|flange> [--teeth N] [--radius R] [--height H] [--holes N] --out <file>");
        return ExitCode::FAILURE;
    };

    let mesh = build_cad_part(&part, teeth, radius, height, holes);
    match super::save_mesh(&mesh, Path::new(&out_p)) {
        Ok(()) => {
            println!(
                "Generated CAD '{}' ({} verts, {} faces) -> {out_p}",
                part,
                mesh.vertices.len(),
                mesh.faces.len()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Generates a parametric CAD mechanical part mesh.
#[must_use]
pub fn build_cad_part(part: &str, teeth: u32, radius: f32, height: f32, holes: u32) -> Mesh {
    match part {
        "gear" | "spur_gear" => {
            geo_kernel::cad_features::generate_spur_gear_solid(&geo_kernel::cad_features::SpurGearParams {
                num_teeth: teeth as usize,
                module_size: (radius * 2.0) / teeth.max(6) as f32,
                thickness: height,
                bore_radius: radius * 0.25,
            })
        }
        "bolt" | "fastener" => geo_kernel::cad_features::generate_fastener_solid(
            &geo_kernel::cad_features::FastenerParams::default(),
        ),
        "nut" | "tslot_nut" => geo_kernel::cad_features::generate_tslot_nut(
            &geo_kernel::cad_features::TSlotNutParams::default(),
        ),
        "flange" => geo_kernel::cad_features::generate_bolted_flange_solid(
            &geo_kernel::cad_features::BoltedFlangeParams {
                outer_radius: radius,
                bore_radius: radius * 0.45,
                thickness: height,
                bolt_circle_radius: radius * 0.72,
                bolt_hole_radius: radius * 0.08,
                bolt_count: holes as usize,
            },
        ),
        "bracket" => geo_kernel::cad_features::generate_flanged_bracket(
            &geo_kernel::cad_features::FlangedBracketParams::default(),
        ),
        _ => create_cube(radius * 2.0),
    }
}
