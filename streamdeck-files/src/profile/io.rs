//! Read/write `.streamDeckProfile` archives.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;

use crate::archive::{read_json, write_json, Archive, ArchiveEntry, ArchivePath};
use crate::error::{Result, StreamDeckError};

use super::types::{
    Action, GridCoord, PackageMetadata, Page, PageId, PageManifest, ProfileId, ProfileLayout,
    ProfileManifest, SdProfile,
};

const PACKAGE_JSON: &str = "package.json";
const PROFILES_PREFIX: &str = "Profiles/";

/// A `.streamDeckProfile` file (wrapped or bare layout).
#[derive(Debug, Clone, PartialEq)]
pub struct StreamDeckProfile {
    /// Present for wrapped exports.
    pub package: Option<PackageMetadata>,
    /// Parsed profile bundle.
    pub profile: SdProfile,
    /// Archive entries outside the parsed profile tree (preserved verbatim).
    pub extra_entries: BTreeMap<ArchivePath, ArchiveEntry>,
}

impl StreamDeckProfile {
    /// Reads a profile from a file path.
    pub fn from_path(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        Self::from_reader(file)
    }

    /// Reads a profile from any reader.
    pub fn from_reader<R: Read + Seek>(reader: R) -> Result<Self> {
        let archive = Archive::from_reader(reader)?;
        Self::from_archive(archive)
    }

    /// Builds a profile model from a parsed archive.
    pub fn from_archive(archive: Archive) -> Result<Self> {
        let layout = detect_layout(&archive)?;
        let (package, profile_parent) = match layout {
            ProfileLayout::Wrapped => {
                let meta: PackageMetadata =
                    read_json(&archive, &ArchivePath::normalize(PACKAGE_JSON)?)?;
                (Some(meta), PROFILES_PREFIX)
            }
            ProfileLayout::Bare => (None, ""),
        };

        let sd_prefix = find_sd_profile_prefix(&archive, profile_parent)?;
        let profile = parse_sd_profile(&archive, &sd_prefix)?;
        let owned = profile_owned_paths(&sd_prefix, &profile);
        let mut extra_entries = BTreeMap::new();
        for (path, entry) in archive.entries() {
            if path.as_str() == PACKAGE_JSON {
                continue;
            }
            if owned.contains(path.as_str()) {
                continue;
            }
            extra_entries.insert(path.clone(), entry.clone());
        }

        Ok(Self {
            package,
            profile,
            extra_entries,
        })
    }

    /// Writes the profile as a ZIP archive.
    pub fn write<W: Write + Seek>(&self, writer: W) -> Result<()> {
        let archive = self.to_archive()?;
        archive.write(writer)
    }

    /// Writes the profile to a file path.
    pub fn write_to_path(&self, path: &Path) -> Result<()> {
        let file = File::create(path)?;
        self.write(file)
    }

    /// Extracts all archive entries to a directory.
    pub fn extract_to(&self, dir: &Path) -> Result<()> {
        let archive = self.to_archive()?;
        for (path, entry) in archive.entries() {
            let out = dir.join(path.as_str().trim_end_matches('/'));
            if entry.is_dir || path.is_dir() {
                std::fs::create_dir_all(&out)?;
                continue;
            }
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(out, &entry.data)?;
        }
        Ok(())
    }

    /// Returns an action at the given page and grid coordinate.
    pub fn get_action(&self, page_id: &PageId, coord: GridCoord) -> Option<&Action> {
        let page = self.profile.pages.iter().find(|p| &p.id == page_id)?;
        let key = coord.to_key();
        page.manifest
            .controllers
            .iter()
            .find_map(|c| c.actions.as_ref()?.get(&key))
    }

    /// Sets or removes an action at the given page and coordinate.
    pub fn set_action(
        &mut self,
        page_id: &PageId,
        coord: GridCoord,
        action: Option<Action>,
    ) -> Result<()> {
        let page = self
            .profile
            .pages
            .iter_mut()
            .find(|p| &p.id == page_id)
            .ok_or_else(|| StreamDeckError::Format(format!("unknown page: {}", page_id.0)))?;

        let keypad = page
            .manifest
            .controllers
            .iter()
            .position(|c| c.controller_type == "Keypad");
        let index = keypad.unwrap_or(0);
        let controller = page
            .manifest
            .controllers
            .get_mut(index)
            .ok_or_else(|| StreamDeckError::Format("page has no controllers".into()))?;

        let actions = controller.actions.get_or_insert_with(BTreeMap::new);
        let key = coord.to_key();
        match action {
            Some(action) => actions.insert(key, action),
            None => actions.remove(&key),
        };
        Ok(())
    }

    /// Rebuilds an in-memory archive from the current model.
    pub fn to_archive(&self) -> Result<Archive> {
        let mut archive = Archive::new();
        for (path, entry) in &self.extra_entries {
            archive.insert(path.clone(), entry.clone());
        }
        if let Some(package) = &self.package {
            write_json(&mut archive, ArchivePath::normalize(PACKAGE_JSON)?, package)?;
        }
        let parent = if self.package.is_some() {
            PROFILES_PREFIX
        } else {
            ""
        };
        write_sd_profile(&mut archive, parent, &self.profile)?;
        Ok(archive)
    }
}

fn detect_layout(archive: &Archive) -> Result<ProfileLayout> {
    if archive.paths().any(|p| p.as_str() == PACKAGE_JSON) {
        return Ok(ProfileLayout::Wrapped);
    }
    if archive.paths().any(|p| p.as_str().contains(".sdProfile")) {
        return Ok(ProfileLayout::Bare);
    }
    Err(StreamDeckError::Format(
        "archive is not a stream deck profile".into(),
    ))
}

fn find_sd_profile_prefix(archive: &Archive, parent_prefix: &str) -> Result<String> {
    for path in archive.paths() {
        let name = path.as_str();
        if !name.starts_with(parent_prefix) {
            continue;
        }
        if let Some(rest) = name.strip_prefix(parent_prefix) {
            if let Some(end) = rest.find(".sdProfile/") {
                let prefix_len = parent_prefix.len() + end + ".sdProfile/".len();
                return Ok(name[..prefix_len].to_string());
            }
        }
    }
    Err(StreamDeckError::Format(
        "could not locate .sdProfile directory in archive".into(),
    ))
}

fn parse_sd_profile(archive: &Archive, prefix: &str) -> Result<SdProfile> {
    let profile_dir = prefix.trim_end_matches('/');
    let id = profile_dir
        .rsplit('/')
        .next()
        .and_then(|s| s.strip_suffix(".sdProfile"))
        .ok_or_else(|| StreamDeckError::Format("invalid .sdProfile path".into()))?;

    let root_manifest_path = ArchivePath::normalize(&format!("{prefix}manifest.json"))?;
    let manifest: ProfileManifest = read_json(archive, &root_manifest_path)?;

    let pages_prefix = format!("{prefix}Profiles/");
    let mut page_ids = Vec::new();
    for path in archive.paths() {
        let name = path.as_str();
        if !name.starts_with(&pages_prefix) {
            continue;
        }
        let rest = name.strip_prefix(&pages_prefix).unwrap();
        if let Some((page_id, remainder)) = rest.split_once('/') {
            if remainder == "manifest.json" {
                page_ids.push(page_id.to_string());
            }
        }
    }
    page_ids.sort();
    page_ids.dedup();

    let mut pages = Vec::new();
    for page_id in page_ids {
        let page_prefix = format!("{pages_prefix}{page_id}/");
        let manifest_path = ArchivePath::normalize(&format!("{page_prefix}manifest.json"))?;
        let manifest: PageManifest = read_json(archive, &manifest_path)?;

        let mut assets = BTreeMap::new();
        for path in archive.paths() {
            let name = path.as_str();
            if !name.starts_with(&page_prefix) {
                continue;
            }
            let rel = name.strip_prefix(&page_prefix).unwrap();
            if rel == "manifest.json" || rel.ends_with('/') {
                continue;
            }
            let entry = archive
                .get(path)
                .ok_or_else(|| StreamDeckError::MissingEntry(name.to_string()))?;
            if !entry.is_dir {
                assets.insert(rel.to_string(), entry.data.clone());
            }
        }

        pages.push(Page {
            id: PageId(page_id),
            manifest,
            assets,
        });
    }

    let mut profile_assets = BTreeMap::new();
    for path in archive.paths() {
        let name = path.as_str();
        if !name.starts_with(prefix) || name.starts_with(&pages_prefix) {
            continue;
        }
        let rel = name.strip_prefix(prefix).unwrap();
        if rel.is_empty() || rel == "manifest.json" || rel.ends_with('/') {
            continue;
        }
        let entry = archive
            .get(path)
            .ok_or_else(|| StreamDeckError::MissingEntry(name.to_string()))?;
        if !entry.is_dir {
            profile_assets.insert(rel.to_string(), entry.data.clone());
        }
    }

    Ok(SdProfile {
        id: ProfileId(id.to_string()),
        manifest,
        pages,
        assets: profile_assets,
    })
}

fn profile_owned_paths(sd_prefix: &str, profile: &SdProfile) -> std::collections::BTreeSet<String> {
    let mut paths = std::collections::BTreeSet::new();
    paths.insert(format!("{sd_prefix}manifest.json"));
    for rel in profile.assets.keys() {
        paths.insert(format!("{sd_prefix}{rel}"));
    }
    let pages_prefix = format!("{sd_prefix}Profiles/");
    for page in &profile.pages {
        let page_prefix = format!("{pages_prefix}{}/", page.id.0);
        paths.insert(format!("{page_prefix}manifest.json"));
        for rel in page.assets.keys() {
            paths.insert(format!("{page_prefix}{rel}"));
        }
    }
    paths
}

fn write_sd_profile(archive: &mut Archive, parent_prefix: &str, profile: &SdProfile) -> Result<()> {
    let prefix = format!("{parent_prefix}{}.sdProfile/", profile.id.0);

    write_json(
        archive,
        ArchivePath::normalize(&format!("{prefix}manifest.json"))?,
        &profile.manifest,
    )?;

    for (rel, data) in &profile.assets {
        archive.insert(
            ArchivePath::normalize(&format!("{prefix}{rel}"))?,
            ArchiveEntry::file(data.clone()),
        );
    }

    for page in &profile.pages {
        let page_prefix = format!("{prefix}Profiles/{}/", page.id.0);
        write_json(
            archive,
            ArchivePath::normalize(&format!("{page_prefix}manifest.json"))?,
            &page.manifest,
        )?;
        for (rel, data) in &page.assets {
            archive.insert(
                ArchivePath::normalize(&format!("{page_prefix}{rel}"))?,
                ArchiveEntry::file(data.clone()),
            );
        }
    }

    Ok(())
}
