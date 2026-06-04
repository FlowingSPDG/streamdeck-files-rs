// String replacement across a profile model and assets.

use std::collections::BTreeMap;

use serde_json::Value;
use streamdeck_files::profile::{PackageMetadata, StreamDeckProfile};

/// Result of a find-and-replace pass.
#[derive(Debug, Default)]
pub struct ReplaceStats {
    pub manifest_fields: usize,
    pub settings_values: usize,
    pub text_assets: usize,
    pub extra_entries: usize,
}

impl ReplaceStats {
    pub fn total(&self) -> usize {
        self.manifest_fields + self.settings_values + self.text_assets + self.extra_entries
    }
}

/// Replaces `from` with `to` everywhere in the profile (JSON strings and UTF-8 text files).
pub fn replace_in_profile(
    profile: &mut StreamDeckProfile,
    from: &str,
    to: &str,
) -> ReplaceStats {
    let mut stats = ReplaceStats::default();

    if let Some(package) = profile.package.as_mut() {
        stats.manifest_fields += replace_in_package(package, from, to);
    }

    stats.manifest_fields += replace_count(&mut profile.profile.manifest.name, from, to);
    stats.manifest_fields +=
        replace_count(&mut profile.profile.manifest.device.model, from, to);
    stats.manifest_fields += replace_count(&mut profile.profile.manifest.device.uuid, from, to);
    stats.manifest_fields +=
        replace_count(&mut profile.profile.manifest.version, from, to);
    stats.manifest_fields +=
        replace_count(&mut profile.profile.manifest.pages.current, from, to);
    if let Some(default) = profile.profile.manifest.pages.default.as_mut() {
        stats.manifest_fields += replace_count(default, from, to);
    }
    for page_id in &mut profile.profile.manifest.pages.pages {
        stats.manifest_fields += replace_count(page_id, from, to);
    }

    for page in &mut profile.profile.pages {
        stats.manifest_fields += replace_count(&mut page.manifest.icon, from, to);
        stats.manifest_fields += replace_count(&mut page.manifest.name, from, to);

        for controller in &mut page.manifest.controllers {
            if let Some(actions) = controller.actions.as_mut() {
                for action in actions.values_mut() {
                    stats.manifest_fields += replace_count(&mut action.name, from, to);
                    stats.manifest_fields += replace_count(&mut action.uuid, from, to);
                    if let Some(plugin) = action.plugin.as_mut() {
                        stats.manifest_fields += replace_count(&mut plugin.name, from, to);
                        stats.manifest_fields += replace_count(&mut plugin.uuid, from, to);
                        stats.manifest_fields += replace_count(&mut plugin.version, from, to);
                    }
                    stats.settings_values += replace_in_value(&mut action.settings, from, to);
                    for state in &mut action.states {
                        stats.manifest_fields += replace_count(&mut state.font_family, from, to);
                        stats.manifest_fields += replace_count(&mut state.font_style, from, to);
                        stats.manifest_fields += replace_count(&mut state.title, from, to);
                        stats.manifest_fields +=
                            replace_count(&mut state.title_alignment, from, to);
                        stats.manifest_fields += replace_count(&mut state.title_color, from, to);
                        if let Some(image) = state.image.as_mut() {
                            stats.manifest_fields += replace_count(image, from, to);
                        }
                    }
                }
            }
        }

        stats.text_assets += replace_in_asset_map(&mut page.assets, from, to);
    }

    stats.text_assets += replace_in_asset_map(&mut profile.profile.assets, from, to);

    for entry in profile.extra_entries.values_mut() {
        if let Ok(text) = std::str::from_utf8(&entry.data) {
            if text.contains(from) {
                entry.data = text.replace(from, to).into_bytes();
                stats.extra_entries += 1;
            }
        }
    }

    stats
}

fn replace_in_package(package: &mut PackageMetadata, from: &str, to: &str) -> usize {
    let mut n = 0;
    n += replace_count(&mut package.app_version, from, to);
    n += replace_count(&mut package.device_model, from, to);
    n += replace_count(&mut package.os_type, from, to);
    if let Some(os_version) = package.os_version.as_mut() {
        n += replace_count(os_version, from, to);
    }
    for plugin in &mut package.required_plugins {
        n += replace_count(plugin, from, to);
    }
    n
}

fn replace_in_asset_map(assets: &mut BTreeMap<String, Vec<u8>>, from: &str, to: &str) -> usize {
    let mut n = 0;
    for data in assets.values_mut() {
        if let Ok(text) = std::str::from_utf8(data) {
            if text.contains(from) {
                *data = text.replace(from, to).into_bytes();
                n += 1;
            }
        }
    }
    n
}

fn replace_count(field: &mut String, from: &str, to: &str) -> usize {
    if field.contains(from) {
        *field = field.replace(from, to);
        1
    } else {
        0
    }
}

fn replace_in_value(value: &mut Value, from: &str, to: &str) -> usize {
    match value {
        Value::String(s) => {
            if s.contains(from) {
                *s = s.replace(from, to);
                1
            } else {
                0
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .map(|item| replace_in_value(item, from, to))
            .sum(),
        Value::Object(map) => map
            .values_mut()
            .map(|item| replace_in_value(item, from, to))
            .sum(),
        _ => 0,
    }
}
