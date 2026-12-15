//! Auto-indexed user studio library at `~/.local/share/plumb3d/library/{materials,alphas,decals,smart_mats}`.

use std::path::{Path, PathBuf};

use crate::brush_alphas::{load_custom_alpha, CustomAlphaImage};
use crate::smart_material::{load_smart_material, SmartMaterialManifest};
use crate::stencil::{load_stencil_image, StencilDecal};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct UserMaterialSet {
    pub name: String,
    pub albedo_path: PathBuf,
    pub normal_path: Option<PathBuf>,
    pub roughness_path: Option<PathBuf>,
    pub metallic_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct UserLibraryIndex {
    pub root: PathBuf,
    pub alphas: Vec<CustomAlphaImage>,
    pub decals: Vec<StencilDecal>,
    pub smart_mats: Vec<SmartMaterialManifest>,
    pub materials: Vec<UserMaterialSet>,
}

/// Returns `~/.local/share/plumb3d/library` (falling back to `.plumb3d/library`).
#[must_use]
pub fn default_library_root() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("plumb3d").join("library")
}

/// Ensures the 4 library subdirectories exist and indexes supported `.png/.jpg/.exr/.pmat` assets.
#[must_use]
pub fn scan_user_library(root: &Path) -> UserLibraryIndex {
    let subdirs = ["materials", "alphas", "decals", "smart_mats"];
    for sub in subdirs {
        let _ = std::fs::create_dir_all(root.join(sub));
    }

    let mut idx = UserLibraryIndex {
        root: root.to_path_buf(),
        ..Default::default()
    };

    for path in list_files(&root.join("alphas")) {
        if is_image_ext(&path) {
            if let Ok(alpha) = load_custom_alpha(&path) {
                idx.alphas.push(alpha);
            }
        }
    }

    for path in list_files(&root.join("decals")) {
        if is_image_ext(&path) {
            if let Ok(decal) = load_stencil_image(&path) {
                idx.decals.push(decal);
            }
        }
    }

    for path in list_files(&root.join("smart_mats")) {
        let is_pmat = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pmat") || e.eq_ignore_ascii_case("json"));
        if is_pmat {
            if let Ok(mat) = load_smart_material(&path) {
                idx.smart_mats.push(mat);
            }
        }
    }

    idx.materials = index_material_sets(&root.join("materials"));
    idx
}

fn index_material_sets(dir: &Path) -> Vec<UserMaterialSet> {
    let files = list_files(dir);
    let mut out = Vec::new();
    for path in &files {
        if !is_image_ext(path) {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("material");
        let lower = stem.to_ascii_lowercase();
        if lower.ends_with("_normal")
            || lower.ends_with("_roughness")
            || lower.ends_with("_metallic")
            || lower.ends_with("_ao")
        {
            continue;
        }
        let base_stem = lower
            .strip_suffix("_albedo")
            .or_else(|| lower.strip_suffix("_basecolor"))
            .unwrap_or(&lower);
        let find_sib = |suffix: &str| -> Option<PathBuf> {
            files.iter().find(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|st| st.to_ascii_lowercase() == format!("{base_stem}{suffix}"))
            }).cloned()
        };
        out.push(UserMaterialSet {
            name: base_stem.to_string(),
            albedo_path: path.clone(),
            normal_path: find_sib("_normal"),
            roughness_path: find_sib("_roughness"),
            metallic_path: find_sib("_metallic"),
        });
    }
    out
}

fn list_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    files
}

fn is_image_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "tga" | "bmp" | "exr" | "hdr"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_user_library_should_create_subdirs_and_index_pmat() {
        let dir = std::env::temp_dir().join("plumb_painter_user_lib_test");
        let _ = std::fs::remove_dir_all(&dir);
        let sm_dir = dir.join("smart_mats");
        std::fs::create_dir_all(&sm_dir).expect("mkdir");
        let manifest = crate::smart_material::SmartMaterialManifest {
            format_version: 1,
            name: "UserTestMat".to_string(),
            layers: Vec::new(),
        };
        crate::smart_material::save_smart_material(&manifest, &sm_dir.join("test.pmat"))
            .expect("save");
        let idx = scan_user_library(&dir);
        assert!(dir.join("alphas").is_dir());
        assert!(dir.join("decals").is_dir());
        assert_eq!(idx.smart_mats.len(), 1);
        assert_eq!(idx.smart_mats[0].name, "UserTestMat");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
