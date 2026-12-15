//! Headless mesh map baking (`plumb-cli bake --in <low> [--high <high>] [--size 1024] --out <prefix>`).

use geo_kernel::{BakeChannel, BakeSettings};
use std::path::Path;
use std::process::ExitCode;

pub fn run_bake(args: &[String]) -> ExitCode {
    let mut in_path: Option<String> = None;
    let mut high_path: Option<String> = None;
    let mut out_prefix: Option<String> = None;
    let mut size: u32 = 1024;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--in" if i + 1 < args.len() => {
                in_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--high" if i + 1 < args.len() => {
                high_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_prefix = Some(args[i + 1].clone());
                i += 2;
            }
            "--size" if i + 1 < args.len() => {
                size = args[i + 1].parse::<u32>().unwrap_or(1024).clamp(64, 4096);
                i += 2;
            }
            _ => i += 1,
        }
    }

    let (Some(in_p), Some(out_p)) = (in_path, out_prefix) else {
        eprintln!("Usage: plumb-cli bake --in <low> [--high <high>] [--size 1024] --out <prefix>");
        return ExitCode::FAILURE;
    };

    let mut low = match super::load_mesh(Path::new(&in_p)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Load error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if low.vertices.values().all(|v| v.uv.length_squared() < 1e-8) {
        low.smart_uv_project(66.0, 0.02);
    }

    let ao_settings = BakeSettings {
        width: size,
        height: size,
        channel: BakeChannel::AmbientOcclusion,
        ao_rays: 16,
        dilation: 2,
    };
    let ao = low.bake_texture(&ao_settings);
    let ao_path = format!("{out_p}_ao.png");
    if let Err(e) = save_rgba(&ao_path, size, size, &ao) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }

    let curv_settings = BakeSettings {
        width: size,
        height: size,
        channel: BakeChannel::Curvature,
        ao_rays: 16,
        dilation: 2,
    };
    let curv = low.bake_texture(&curv_settings);
    let curv_path = format!("{out_p}_curvature.png");
    if let Err(e) = save_rgba(&curv_path, size, size, &curv) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }

    if let Some(hp) = high_path {
        let high = match super::load_mesh(Path::new(&hp)) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("High-poly load error: {e}");
                return ExitCode::FAILURE;
            }
        };
        let nrm = low.bake_normal_map_high_to_low(&high, size, size, 0.25, 8);
        let nrm_path = format!("{out_p}_normal.png");
        if let Err(e) = save_rgba(&nrm_path, size, size, &nrm) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        println!("Baked: {ao_path}, {curv_path}, {nrm_path}");
    } else {
        println!("Baked: {ao_path}, {curv_path}");
    }

    ExitCode::SUCCESS
}

fn save_rgba(path: &str, w: u32, h: u32, pixels: &[u8]) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(w, h, pixels.to_vec())
        .ok_or_else(|| format!("Invalid RGBA buffer for {path}"))?;
    img.save(path).map_err(|e| format!("Failed saving {path}: {e}"))
}
