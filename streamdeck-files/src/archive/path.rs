//! Normalized paths inside ZIP archives.

use std::fmt;
use std::str::FromStr;

use crate::error::{Result, StreamDeckError};

/// A logical path inside a Stream Deck archive (always uses `/`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArchivePath(String);

impl ArchivePath {
    /// Normalizes a raw ZIP entry name.
    pub fn normalize(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(StreamDeckError::Format("empty archive path".into()));
        }
        if trimmed.contains("..") {
            return Err(StreamDeckError::Format(format!(
                "path traversal not allowed: {raw}"
            )));
        }

        let unified = trimmed.replace('\\', "/");
        let mut parts = Vec::new();
        for part in unified.split('/') {
            if part.is_empty() || part == "." {
                continue;
            }
            parts.push(part);
        }

        if parts.is_empty() {
            return Err(StreamDeckError::Format(format!("invalid path: {raw}")));
        }

        let mut path = parts.join("/");
        if unified.ends_with('/') && !path.ends_with('/') {
            path.push('/');
        }

        Ok(Self(path))
    }

    /// Creates a path from already-normalized components (no `..`).
    pub fn from_parts(parts: &[&str]) -> Result<Self> {
        Self::normalize(&parts.join("/"))
    }

    /// Borrows the path as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns true if this path denotes a directory (trailing `/`).
    pub fn is_dir(&self) -> bool {
        self.0.ends_with('/')
    }

    /// Appends a segment, preserving directory semantics.
    pub fn join(&self, segment: &str) -> Result<Self> {
        let base = self.0.trim_end_matches('/');
        Self::normalize(&format!("{base}/{segment}"))
    }
}

impl fmt::Display for ArchivePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ArchivePath {
    type Err = StreamDeckError;

    fn from_str(s: &str) -> Result<Self> {
        Self::normalize(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_backslashes() {
        let path = ArchivePath::normalize(r"foo\bar\manifest.json").unwrap();
        assert_eq!(path.as_str(), "foo/bar/manifest.json");
    }

    #[test]
    fn preserves_trailing_slash() {
        let path = ArchivePath::normalize("Profiles/").unwrap();
        assert!(path.is_dir());
    }
}
