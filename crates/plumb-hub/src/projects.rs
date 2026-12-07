//! Project discovery, persistent recent-list storage, and `.plmb` file operations.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Metadata for a discovered `.plmb` project file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectEntry {
    pub path: PathBuf,
    pub name: String,
    pub size_bytes: u64,
    pub modified_secs: u64,
    pub size_label: String,
    pub age_label: String,
}

/// Returns the user's home directory, falling back to `.`.
#[must_use]
pub fn user_home_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
}

fn recent_store_path() -> PathBuf {
    user_home_dir().join(".plumb3d").join("hub_recent.txt")
}

/// Persists a `.plmb` path into `~/.plumb3d/hub_recent.txt` so browsed files survive restarts.
pub fn save_recent_project(path: &Path) {
    let raw = path.to_string_lossy();
    if raw.chars().any(|c| c.is_control()) || !path.exists() {
        return;
    }
    let store = recent_store_path();
    if let Some(parent) = store.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut lines = load_recent_paths();
    let target = path.to_path_buf();
    lines.retain(|p| p != &target);
    lines.insert(0, target);
    lines.truncate(32);

    let serialized: String = lines
        .iter()
        .map(|p| format!("{}\n", p.to_string_lossy()))
        .collect();
    let _ = std::fs::write(&store, serialized);
}

/// Removes a `.plmb` path from `~/.plumb3d/hub_recent.txt`.
pub fn remove_recent_project(path: &Path) {
    let store = recent_store_path();
    let mut lines = load_recent_paths();
    lines.retain(|p| p != path);
    let serialized: String = lines
        .iter()
        .map(|p| format!("{}\n", p.to_string_lossy()))
        .collect();
    let _ = std::fs::write(&store, serialized);
}

fn load_recent_paths() -> Vec<PathBuf> {
    let Ok(contents) = std::fs::read_to_string(recent_store_path()) else {
        return Vec::new();
    };
    contents
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.chars().any(|c| c.is_control()))
        .map(PathBuf::from)
        .collect()
}

/// Scans standard Plumb directories and persistent recent paths, sorted newest-first.
#[must_use]
pub fn scan_projects() -> Vec<ProjectEntry> {
    let home_path = user_home_dir();
    let dirs = [
        home_path.join("Documents").join("Plumb3D"),
        home_path.join(".plumb3d").join("handoff"),
        home_path.join(".plumb3d").join("autosave"),
    ];

    let mut seen = HashSet::new();
    let mut candidates = Vec::new();

    for p in load_recent_paths() {
        if p.exists() && p.extension().and_then(|e| e.to_str()) == Some("plmb") && seen.insert(p.clone()) {
            candidates.push(p);
        }
    }

    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("plmb") && seen.insert(p.clone()) {
                candidates.push(p);
            }
        }
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut projects: Vec<ProjectEntry> = candidates
        .into_iter()
        .map(|p| build_project_entry(p, now_secs))
        .collect();

    projects.sort_by(|a, b| {
        b.modified_secs
            .cmp(&a.modified_secs)
            .then_with(|| a.name.cmp(&b.name))
    });
    projects
}

fn build_project_entry(path: PathBuf, now_secs: u64) -> ProjectEntry {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("project.plmb")
        .to_string();

    let (size_bytes, modified_secs) = match std::fs::metadata(&path) {
        Ok(meta) => {
            let secs = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            (meta.len(), secs)
        }
        Err(_) => (0, 0),
    };

    ProjectEntry {
        path,
        name,
        size_bytes,
        modified_secs,
        size_label: format_file_size(size_bytes),
        age_label: format_age(now_secs, modified_secs),
    }
}

/// Sanitizes a raw project name into a safe filename stem.
#[must_use]
pub fn sanitize_project_stem(raw_name: &str) -> String {
    let clean: String = raw_name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if clean.is_empty() {
        "MyScene".to_string()
    } else {
        clean
    }
}

/// Creates a starter `.plmb` scene file in `~/Documents/Plumb3D` and records it in recents.
pub fn create_starter_plmb(raw_name: &str) -> Option<PathBuf> {
    let stem = sanitize_project_stem(raw_name);
    let dir = user_home_dir().join("Documents").join("Plumb3D");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.plmb", stem));
    let mesh = geo_kernel::Primitives::create_cube(2.0);
    std::fs::write(&path, mesh.to_plmb(&stem)).ok()?;
    save_recent_project(&path);
    Some(path)
}

/// Renames an existing `.plmb` file in its current directory.
pub fn rename_project(path: &Path, new_raw_name: &str) -> Result<PathBuf, String> {
    let stem = sanitize_project_stem(new_raw_name);
    let Some(parent) = path.parent() else {
        return Err("Invalid project path".to_string());
    };
    let target = parent.join(format!("{}.plmb", stem));
    if target == path {
        return Ok(target);
    }
    if target.exists() {
        return Err(format!("{}.plmb already exists", stem));
    }
    std::fs::rename(path, &target).map_err(|e| format!("Rename failed: {e}"))?;
    remove_recent_project(path);
    save_recent_project(&target);
    Ok(target)
}

/// Deletes a `.plmb` file from disk and removes it from recent history.
pub fn delete_project(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| format!("Delete failed: {e}"))?;
    remove_recent_project(path);
    Ok(())
}

/// Opens the containing folder of `path` in the OS file manager.
pub fn open_containing_folder(path: &Path) {
    let folder = path.parent().unwrap_or(path);
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(folder).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(folder).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(folder).spawn();
}

#[must_use]
pub fn format_file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[must_use]
pub fn format_age(now_secs: u64, modified_secs: u64) -> String {
    if modified_secs == 0 || now_secs < modified_secs {
        return "unknown".to_string();
    }
    let diff = now_secs - modified_secs;
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86_400)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_project_stem_when_invalid_chars_should_strip_or_fallback() {
        assert_eq!(sanitize_project_stem("My Robot/01!"), "MyRobot01");
        assert_eq!(sanitize_project_stem("///"), "MyScene");
        assert_eq!(sanitize_project_stem("sci_fi-ship"), "sci_fi-ship");
    }

    #[test]
    fn test_format_file_size_when_varied_bytes_should_format_units() {
        assert_eq!(format_file_size(512), "512 B");
        assert_eq!(format_file_size(2048), "2.0 KB");
        assert_eq!(format_file_size(2 * 1024 * 1024), "2.0 MB");
    }

    #[test]
    fn test_format_age_when_elapsed_seconds_should_format_human_readable() {
        assert_eq!(format_age(1000, 975), "just now");
        assert_eq!(format_age(1000, 700), "5m ago");
        assert_eq!(format_age(10_000, 2800), "2h ago");
        assert_eq!(format_age(200_000, 10_000), "2d ago");
    }
}
