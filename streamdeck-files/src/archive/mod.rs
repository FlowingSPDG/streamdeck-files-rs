//! ZIP archive layer with normalized logical paths.

mod path;

use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};

pub use path::ArchivePath;

use crate::error::{Result, StreamDeckError};
use crate::StreamDeckError as Error;

/// In-memory ZIP contents keyed by normalized archive paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Archive {
    entries: BTreeMap<ArchivePath, ArchiveEntry>,
}

/// A single file or directory placeholder inside an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    /// File bytes; empty for directory-only entries.
    pub data: Vec<u8>,
    /// Whether this entry represents a directory.
    pub is_dir: bool,
}

impl Archive {
    /// Creates an empty archive.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns all normalized paths in lexicographic order.
    pub fn paths(&self) -> impl Iterator<Item = &ArchivePath> {
        self.entries.keys()
    }

    /// Looks up an entry by path.
    pub fn get(&self, path: &ArchivePath) -> Option<&ArchiveEntry> {
        self.entries.get(path)
    }

    /// Inserts or replaces an entry.
    pub fn insert(&mut self, path: ArchivePath, entry: ArchiveEntry) {
        self.entries.insert(path, entry);
    }

    /// Removes an entry.
    pub fn remove(&mut self, path: &ArchivePath) -> Option<ArchiveEntry> {
        self.entries.remove(path)
    }

    /// Reads a ZIP archive from any reader.
    pub fn from_reader<R: Read + Seek>(reader: R) -> Result<Self> {
        let mut archive = zip::ZipArchive::new(reader)?;
        let mut entries = BTreeMap::new();

        for index in 0..archive.len() {
            let mut file = archive.by_index(index)?;
            let raw_name = file.name().to_owned();
            let path = ArchivePath::normalize(&raw_name)
                .map_err(|e| StreamDeckError::Format(e.to_string()))?;

            if file.is_dir() || path.as_str().ends_with('/') {
                entries.insert(
                    path,
                    ArchiveEntry {
                        data: Vec::new(),
                        is_dir: true,
                    },
                );
                continue;
            }

            let mut data = Vec::new();
            file.read_to_end(&mut data)?;
            entries.insert(
                path,
                ArchiveEntry {
                    data,
                    is_dir: false,
                },
            );
        }

        Ok(Self { entries })
    }

    /// Writes the archive to a writer as a deflate ZIP.
    pub fn write<W: Write + Seek>(&self, writer: W) -> Result<()> {
        let mut zip = zip::ZipWriter::new(writer);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for (path, entry) in &self.entries {
            if entry.is_dir {
                zip.add_directory(path.as_str(), options)?;
                continue;
            }
            zip.start_file(path.as_str(), options)?;
            zip.write_all(&entry.data)?;
        }

        zip.finish()?;
        Ok(())
    }

    /// Returns raw entry map (for round-trip preservation).
    pub fn entries(&self) -> &BTreeMap<ArchivePath, ArchiveEntry> {
        &self.entries
    }

    /// Builds an archive from a map of paths to file bytes (no directory entries).
    pub fn from_files(files: BTreeMap<ArchivePath, Vec<u8>>) -> Self {
        let entries = files
            .into_iter()
            .map(|(path, data)| {
                (
                    path,
                    ArchiveEntry {
                        data,
                        is_dir: false,
                    },
                )
            })
            .collect();
        Self { entries }
    }

    /// Merges another archive's entries into this one.
    pub fn merge(&mut self, other: Archive) {
        self.entries.extend(other.entries);
    }
}

impl ArchiveEntry {
    /// Directory placeholder entry.
    pub fn directory() -> Self {
        Self {
            data: Vec::new(),
            is_dir: true,
        }
    }

    /// File entry with content.
    pub fn file(data: Vec<u8>) -> Self {
        Self {
            data,
            is_dir: false,
        }
    }
}

/// Reads JSON from an archive entry.
pub fn read_json<T: serde::de::DeserializeOwned>(
    archive: &Archive,
    path: &ArchivePath,
) -> Result<T> {
    let entry = archive
        .get(path)
        .ok_or_else(|| Error::MissingEntry(path.to_string()))?;
    if entry.is_dir {
        return Err(Error::Format(format!(
            "expected file, found directory: {path}"
        )));
    }
    Ok(serde_json::from_slice(&entry.data)?)
}

/// Writes JSON into the archive at `path`.
pub fn write_json<T: serde::Serialize>(
    archive: &mut Archive,
    path: ArchivePath,
    value: &T,
) -> Result<()> {
    let data = serde_json::to_vec(value)?;
    archive.insert(path, ArchiveEntry::file(data));
    Ok(())
}
