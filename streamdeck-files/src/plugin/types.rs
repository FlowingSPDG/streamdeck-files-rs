//! Serde types for Stream Deck plugin manifests.

#![allow(missing_docs)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Plugin bundle folder name without `.sdPlugin` (reverse-DNS id).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PluginId(pub String);

/// Root `manifest.json` inside a `.sdPlugin` bundle (partial SDK schema).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginManifest {
    #[serde(rename = "Actions", default)]
    pub actions: Vec<PluginActionDefinition>,
    #[serde(rename = "SDKVersion", default)]
    pub sdk_version: u32,
    #[serde(rename = "Author", default)]
    pub author: String,
    #[serde(rename = "CodePath", default, skip_serializing_if = "Option::is_none")]
    pub code_path: Option<String>,
    #[serde(
        rename = "CodePathMac",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub code_path_mac: Option<String>,
    #[serde(
        rename = "CodePathWin",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub code_path_win: Option<String>,
    #[serde(rename = "Description", default)]
    pub description: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Icon", default)]
    pub icon: String,
    #[serde(rename = "URL", default)]
    pub url: String,
    #[serde(rename = "Version", default)]
    pub version: String,
    #[serde(rename = "UUID", default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(rename = "OS", default)]
    pub os: Vec<OsRequirement>,
    #[serde(rename = "Software", default)]
    pub software: Option<SoftwareRequirement>,
    #[serde(rename = "Category", default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(
        rename = "PropertyInspectorPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub property_inspector_path: Option<String>,
    #[serde(
        rename = "ApplicationsToMonitor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub applications_to_monitor: Option<Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Action template declared in a plugin manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginActionDefinition {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "UUID")]
    pub uuid: String,
    #[serde(rename = "Icon", default)]
    pub icon: String,
    #[serde(rename = "Tooltip", default)]
    pub tooltip: String,
    #[serde(rename = "States", default)]
    pub states: Vec<Value>,
    #[serde(
        rename = "PropertyInspectorPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub property_inspector_path: Option<String>,
    #[serde(rename = "SupportedInMultiActions", default)]
    pub supported_in_multi_actions: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// OS requirement block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OsRequirement {
    #[serde(rename = "Platform")]
    pub platform: String,
    #[serde(rename = "MinimumVersion", default)]
    pub minimum_version: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Stream Deck app version requirement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftwareRequirement {
    #[serde(rename = "MinimumVersion", default)]
    pub minimum_version: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Parsed `.sdPlugin` bundle.
#[derive(Debug, Clone, PartialEq)]
pub struct SdPlugin {
    /// Bundle id (folder name without extension).
    pub id: PluginId,
    /// Parsed manifest.
    pub manifest: PluginManifest,
    /// All files relative to the bundle root.
    pub files: BTreeMap<String, Vec<u8>>,
}
