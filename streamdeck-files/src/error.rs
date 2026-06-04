//! Error types for streamdeck-files.

use std::io;
use std::path::PathBuf;

/// Errors returned by this crate.
#[derive(Debug, thiserror::Error)]
pub enum StreamDeckError {
    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] io::Error),

    /// ZIP archive error.
    #[error("zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    /// JSON (de)serialization error.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// Archive or manifest structure is invalid.
    #[error("invalid format: {0}")]
    Format(String),

    /// Expected archive entry was not found.
    #[error("missing entry: {0}")]
    MissingEntry(String),

    /// Identifier could not be parsed.
    #[error("invalid id: {0}")]
    InvalidId(String),

    /// Path operation failed.
    #[error("path error at {path}: {message}")]
    Path {
        /// Path involved in the error.
        path: PathBuf,
        /// Human-readable message.
        message: String,
    },
}

/// Crate-wide result type.
pub type Result<T> = std::result::Result<T, StreamDeckError>;
