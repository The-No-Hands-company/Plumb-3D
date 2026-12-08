//! Atomic write-then-rename file persistence (Blueprint L13).
//!
//! Writes payload to a sibling temporary file, flushes to disk, and atomically renames over the
//! destination path so crashes or power loss never corrupt existing project files.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn sibling_temp_path(target: &Path) -> PathBuf {
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("plumb_tmp");
    let pid = std::process::id();
    target.with_file_name(format!(".{}.{}.tmp", file_name, pid))
}

/// Atomically writes `bytes` to `target` using write + `sync_all` + `rename`.
pub fn write_bytes_atomic(target: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = sibling_temp_path(target);
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, target)?;
    Ok(())
}

/// Atomically writes a UTF-8 string `text` to `target`.
pub fn write_str_atomic(target: &Path, text: &str) -> io::Result<()> {
    write_bytes_atomic(target, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_bytes_atomic_when_valid_path_should_persist_without_leaving_temp_file() {
        let dir = std::env::temp_dir().join("plumb_atomic_save_test");
        let target = dir.join("sample.plmb");
        let _ = std::fs::remove_dir_all(&dir);

        write_bytes_atomic(&target, b"PLUMB_TEST_DATA").expect("atomic write");
        let read_back = std::fs::read(&target).expect("read back");
        assert_eq!(read_back, b"PLUMB_TEST_DATA");
        assert!(!sibling_temp_path(&target).exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
