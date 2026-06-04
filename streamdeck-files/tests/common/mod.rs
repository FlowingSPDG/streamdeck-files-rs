//! Shared helpers for integration tests.

use std::path::{Path, PathBuf};

/// Returns a fixture path from `STREAMDECK_FIXTURE_DIR` or a default under Downloads.
pub fn fixture_path(file_name: &str) -> PathBuf {
    if let Ok(dir) = std::env::var("STREAMDECK_FIXTURE_DIR") {
        return Path::new(&dir).join(file_name);
    }
    PathBuf::from("/Users/flowingspdg/Downloads").join(file_name)
}

/// Skips the test when the fixture file is missing.
pub fn require_fixture(file_name: &str) -> Option<PathBuf> {
    let path = fixture_path(file_name);
    if path.is_file() {
        Some(path)
    } else {
        eprintln!("skipping: fixture not found at {}", path.display());
        None
    }
}
