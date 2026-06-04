//! Read/write `.streamDeckPlugin` archives.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;

use crate::archive::{Archive, ArchiveEntry, ArchivePath};
use crate::error::{Result, StreamDeckError};

use super::types::{PluginId, PluginManifest, SdPlugin};

/// A `.streamDeckPlugin` distribution archive.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamDeckPlugin {
    /// Parsed plugin bundle.
    pub bundle: SdPlugin,
    /// Entries outside the bundle directory (usually empty).
    pub extra_entries: BTreeMap<ArchivePath, ArchiveEntry>,
}

impl StreamDeckPlugin {
    /// Reads a plugin archive from a path.
    pub fn from_path(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        Self::from_reader(file)
    }

    /// Reads a plugin archive from any reader.
    pub fn from_reader<R: Read + Seek>(reader: R) -> Result<Self> {
        let archive = Archive::from_reader(reader)?;
        Self::from_archive(archive)
    }

    /// Builds from a parsed archive.
    pub fn from_archive(archive: Archive) -> Result<Self> {
        let prefix = find_sd_plugin_prefix(&archive)?;
        let bundle = parse_sd_plugin(&archive, &prefix)?;
        let owned = plugin_owned_paths(&prefix, &bundle);
        let mut extra_entries = BTreeMap::new();
        for (path, entry) in archive.entries() {
            if owned.contains(path.as_str()) {
                continue;
            }
            extra_entries.insert(path.clone(), entry.clone());
        }
        Ok(Self {
            bundle,
            extra_entries,
        })
    }

    /// Returns the parsed plugin manifest.
    pub fn manifest(&self) -> &PluginManifest {
        &self.bundle.manifest
    }

    /// Writes the plugin archive.
    pub fn write<W: Write + Seek>(&self, writer: W) -> Result<()> {
        self.to_archive()?.write(writer)
    }

    /// Writes to a file path.
    pub fn write_to_path(&self, path: &Path) -> Result<()> {
        let file = File::create(path)?;
        self.write(file)
    }

    /// Rebuilds the in-memory archive.
    pub fn to_archive(&self) -> Result<Archive> {
        let mut archive = Archive::new();
        for (path, entry) in &self.extra_entries {
            archive.insert(path.clone(), entry.clone());
        }
        write_sd_plugin(&mut archive, &self.bundle)?;
        Ok(archive)
    }
}

fn find_sd_plugin_prefix(archive: &Archive) -> Result<String> {
    for path in archive.paths() {
        let name = path.as_str();
        if let Some(idx) = name.find(".sdPlugin/") {
            let prefix_len = idx + ".sdPlugin/".len();
            return Ok(name[..prefix_len].to_string());
        }
    }
    Err(StreamDeckError::Format(
        "could not locate .sdPlugin directory in archive".into(),
    ))
}

fn parse_sd_plugin(archive: &Archive, prefix: &str) -> Result<SdPlugin> {
    let bundle_dir = prefix.trim_end_matches('/');
    let id = bundle_dir
        .rsplit('/')
        .next()
        .and_then(|s| s.strip_suffix(".sdPlugin"))
        .ok_or_else(|| StreamDeckError::Format("invalid .sdPlugin path".into()))?;

    let mut files = BTreeMap::new();
    for path in archive.paths() {
        let name = path.as_str();
        if !name.starts_with(prefix) {
            continue;
        }
        let rel = name.strip_prefix(prefix).unwrap();
        if rel.is_empty() || rel.ends_with('/') {
            continue;
        }
        let entry = archive
            .get(path)
            .ok_or_else(|| StreamDeckError::MissingEntry(name.to_string()))?;
        if !entry.is_dir {
            files.insert(rel.to_string(), entry.data.clone());
        }
    }

    let manifest_bytes = files
        .get("manifest.json")
        .ok_or_else(|| StreamDeckError::MissingEntry(format!("{prefix}manifest.json")))?;
    let manifest: PluginManifest = serde_json::from_slice(manifest_bytes)?;

    Ok(SdPlugin {
        id: PluginId(id.to_string()),
        manifest,
        files,
    })
}

fn plugin_owned_paths(prefix: &str, bundle: &SdPlugin) -> std::collections::BTreeSet<String> {
    let mut paths = std::collections::BTreeSet::new();
    for rel in bundle.files.keys() {
        paths.insert(format!("{prefix}{rel}"));
    }
    paths
}

fn write_sd_plugin(archive: &mut Archive, bundle: &SdPlugin) -> Result<()> {
    let prefix = format!("{}.sdPlugin/", bundle.id.0);
    for (rel, data) in &bundle.files {
        archive.insert(
            ArchivePath::normalize(&format!("{prefix}{rel}"))?,
            ArchiveEntry::file(data.clone()),
        );
    }
    Ok(())
}
