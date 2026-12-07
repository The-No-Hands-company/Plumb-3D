//! Studio application metadata, binary detection, and process launching.

use std::path::{Path, PathBuf};

/// Static metadata for a primary Plumb Studio application.
#[derive(Debug, Clone, Copy)]
pub struct StudioAppSpec {
    pub bin_name: &'static str,
    pub title: &'static str,
    pub version: &'static str,
    pub description: &'static str,
    pub accent_rgb: (u8, u8, u8),
}

const MODELER_CARGO_TOML: &str = include_str!("../../plumb-modeler/Cargo.toml");
const SCULPTOR_CARGO_TOML: &str = include_str!("../../plumb-sculptor/Cargo.toml");
const CAD_CARGO_TOML: &str = include_str!("../../plumb-cad/Cargo.toml");

/// Parses the `version = "X.Y.Z"` field from a `Cargo.toml` string at zero runtime cost.
#[must_use]
pub fn parse_cargo_version(cargo_toml: &str) -> &str {
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("version") {
            let rest = rest.trim_start();
            if let Some(val) = rest.strip_prefix('=') {
                let cleaned = val.trim().trim_matches('"');
                if !cleaned.is_empty() {
                    return cleaned;
                }
            }
        }
    }
    "0.0.0"
}

/// Returns the 3 primary studio applications with live compile-time versions from their manifests.
#[must_use]
pub fn primary_studio_apps() -> [StudioAppSpec; 3] {
    [
        StudioAppSpec {
            bin_name: "plumb-modeler",
            title: "Plumb Modeler",
            version: parse_cargo_version(MODELER_CARGO_TOML),
            description: "Polygon, SubD, Meshlet DAG virtualization, SoA Micro-Displacement, Live GPU Mandelbulb/SDF & PBR Map Baking.",
            accent_rgb: (110, 185, 255),
        },
        StudioAppSpec {
            bin_name: "plumb-sculptor",
            title: "Plumb Sculptor",
            version: parse_cargo_version(SCULPTOR_CARGO_TOML),
            description: "Dedicated digital clay studio with DynTopo, MatCap shading, and organic brush tools.",
            accent_rgb: (226, 179, 87),
        },
        StudioAppSpec {
            bin_name: "plumb-cad",
            title: "Plumb CAD",
            version: parse_cargo_version(CAD_CARGO_TOML),
            description: "Parametric 2D/3D Sketcher, Assemblies, Drafting, Sheet Metal, FEA, CAM & Mold.",
            accent_rgb: (100, 220, 185),
        },
    ]
}

/// Secondary specialized suite apps shown in the Coming Soon grid.
pub const COMING_SOON_APPS: &[(&str, &str, (u8, u8, u8))] = &[
    ("Plumb Print", "Additive Manufacturing, Supports, Hollowing, Wall-Thickness & Slicer", (120, 220, 170)),
    ("Plumb Painter", "3D PBR Brush Painting, Layer Stacks, Smart Masks & Map Baking", (255, 165, 100)),
    ("Plumb Materials", "2D Procedural Texture & MaterialX / WGSL Shader Graph", (245, 130, 165)),
    ("Plumb Animator", "Rigging, Weights, Keyframes, F-Curves, Blendshapes & Lip-Sync", (165, 145, 255)),
    ("Plumb Motion", "Mocap Cleanup, Skeleton Retargeting, Motion Matching & Crowds", (135, 175, 255)),
    ("Plumb Simulator", "Rigid Body Dynamics, Voronoi Fracture, Fluids, Smoke & Particles", (255, 120, 120)),
    ("Plumb Tailor", "2D-Pattern Garment Design, Sewing Seams & Cloth Draping", (235, 160, 220)),
    ("Plumb Groom", "Hair, Fur & Feather Grooming, Guide Curves & Strand Physics", (215, 185, 125)),
    ("Plumb Nodes", "Procedural Geometry Nodes, Scattering & MoGraph Effectors", (110, 225, 210)),
    ("Plumb Terrain", "Hydraulic/Thermal Erosion, Biomes, Splatmaps, Roads & Foliage", (130, 215, 120)),
    ("Plumb Stage", "World Layout, Lighting, Cameras, Path Tracer & Web Configurator", (255, 205, 95)),
    ("Plumb Scan", "Photogrammetry, LiDAR Point-Cloud Cleanup, Delighting & Splats", (140, 210, 240)),
    ("Plumb Compositor", "Render-Pass Node Compositing, Color Grading, Matchmove & Sequencer", (195, 155, 245)),
    ("Plumb Grease", "2D-in-3D Grease Pencil Sketching, Storyboarding & Animatics", (255, 185, 150)),
    ("Plumb XR", "6-DoF VR Sculpting, Posing & Tracked Virtual Camera Scouting", (120, 235, 235)),
];

#[must_use]
pub fn binary_filename(bin_name: &str) -> String {
    format!("{}{}", bin_name, std::env::consts::EXE_SUFFIX)
}

/// Resolves an installed studio executable in the Hub's sibling directory or on `PATH`.
#[must_use]
pub fn resolve_app_executable(bin_name: &str) -> Option<PathBuf> {
    let exe_name = binary_filename(bin_name);
    if let Ok(curr) = std::env::current_exe() {
        if let Some(dir) = curr.parent() {
            let sibling = dir.join(&exe_name);
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(&exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Launches a studio application executable, optionally opening a `.plmb` project file.
pub fn launch_studio_app(bin_name: &str, project: Option<&Path>) -> String {
    let exe_name = binary_filename(bin_name);
    let resolved = resolve_app_executable(bin_name);
    let program = resolved
        .as_deref()
        .unwrap_or_else(|| Path::new(&exe_name));

    let mut cmd = std::process::Command::new(program);
    if let Some(p) = project {
        cmd.arg("--open").arg(p);
    }
    match cmd.spawn() {
        Ok(_) => format!("Launched {}!", bin_name),
        Err(e) => format!("Failed to launch {}: {}", bin_name, e),
    }
}

/// Opens an external URL in the system default browser.
pub fn open_url(url: &str) {
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cargo_version_when_valid_manifest_should_extract_semver() {
        let sample = "[package]\nname = \"plumb-modeler\"\nversion = \"1.85.0\"\nedition = \"2021\"\n";
        assert_eq!(parse_cargo_version(sample), "1.85.0");
    }

    #[test]
    fn test_primary_studio_apps_when_loaded_should_have_non_empty_versions() {
        for app in primary_studio_apps() {
            assert_ne!(app.version, "0.0.0");
            assert!(!app.bin_name.is_empty());
        }
    }
}
