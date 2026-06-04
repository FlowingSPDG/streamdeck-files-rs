//! Serde types for Stream Deck profile manifests.

#![allow(missing_docs)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Profile bundle identifier (UUID folder name without extension).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProfileId(pub String);

/// Page (folder) identifier inside a profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PageId(pub String);

/// Grid position: `col` and `row` map to the `"col,row"` action key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GridCoord {
    /// Column index (first number in `"col,row"`).
    pub col: u8,
    /// Row index (second number in `"col,row"`).
    pub row: u8,
}

impl GridCoord {
    /// Parses a coordinate key such as `"0,1"`.
    pub fn from_key(key: &str) -> Option<Self> {
        let (col, row) = key.split_once(',')?;
        Some(Self {
            col: col.parse().ok()?,
            row: row.parse().ok()?,
        })
    }

    /// Formats this coordinate as an action map key.
    pub fn to_key(self) -> String {
        format!("{},{}", self.col, self.row)
    }
}

/// Export metadata at the root of wrapped `.streamDeckProfile` files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageMetadata {
    /// Stream Deck application version that produced the export.
    #[serde(rename = "AppVersion")]
    pub app_version: String,
    /// Target device model code.
    #[serde(rename = "DeviceModel")]
    pub device_model: String,
    /// Optional device-specific settings blob.
    #[serde(
        rename = "DeviceSettings",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub device_settings: Option<Value>,
    /// Package format version number.
    #[serde(rename = "FormatVersion")]
    pub format_version: u32,
    /// Operating system family.
    #[serde(rename = "OSType")]
    pub os_type: String,
    /// Operating system version string.
    #[serde(rename = "OSVersion", default, skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    /// Plugin bundle IDs required by this profile.
    #[serde(rename = "RequiredPlugins", default)]
    pub required_plugins: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Root `{uuid}.sdProfile/manifest.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileManifest {
    #[serde(rename = "Device")]
    pub device: DeviceInfo,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Pages")]
    pub pages: PagesInfo,
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Device binding in a profile manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceInfo {
    #[serde(rename = "Model")]
    pub model: String,
    #[serde(rename = "UUID", default)]
    pub uuid: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Page list and navigation state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PagesInfo {
    #[serde(rename = "Current")]
    pub current: String,
    #[serde(rename = "Default", default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(rename = "Pages")]
    pub pages: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Page folder `manifest.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageManifest {
    #[serde(rename = "Controllers")]
    pub controllers: Vec<Controller>,
    #[serde(rename = "Icon", default)]
    pub icon: String,
    #[serde(rename = "Name", default)]
    pub name: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Keypad or encoder section within a page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Controller {
    #[serde(rename = "Type")]
    pub controller_type: String,
    #[serde(rename = "Actions", default)]
    pub actions: Option<BTreeMap<String, Action>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// A single button or dial action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    #[serde(rename = "ActionID")]
    pub action_id: Uuid,
    #[serde(rename = "LinkedTitle", default)]
    pub linked_title: bool,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Plugin", default)]
    pub plugin: Option<PluginRef>,
    #[serde(rename = "Resources", default)]
    pub resources: Option<Value>,
    #[serde(rename = "Settings", default)]
    pub settings: Value,
    #[serde(rename = "State", default)]
    pub state: u32,
    #[serde(rename = "States", default)]
    pub states: Vec<ActionState>,
    #[serde(rename = "UUID")]
    pub uuid: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Visual state for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionState {
    #[serde(rename = "FontFamily", default)]
    pub font_family: String,
    #[serde(rename = "FontSize", default)]
    pub font_size: u16,
    #[serde(rename = "FontStyle", default)]
    pub font_style: String,
    #[serde(rename = "FontUnderline", default)]
    pub font_underline: bool,
    #[serde(rename = "Image", default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(rename = "OutlineThickness", default)]
    pub outline_thickness: u32,
    #[serde(rename = "ShowTitle", default)]
    pub show_title: bool,
    #[serde(rename = "Title", default)]
    pub title: String,
    #[serde(rename = "TitleAlignment", default)]
    pub title_alignment: String,
    #[serde(rename = "TitleColor", default)]
    pub title_color: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Plugin reference embedded in an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginRef {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "UUID")]
    pub uuid: String,
    #[serde(rename = "Version", default)]
    pub version: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// One page inside a profile, with assets and parsed manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// Page folder id.
    pub id: PageId,
    /// Parsed page manifest.
    pub manifest: PageManifest,
    /// Files under this page directory (relative paths, e.g. `Images/foo.png`).
    pub assets: BTreeMap<String, Vec<u8>>,
}

/// Parsed `.sdProfile` bundle.
#[derive(Debug, Clone, PartialEq)]
pub struct SdProfile {
    /// Profile folder id (UUID without `.sdProfile`).
    pub id: ProfileId,
    /// Root manifest.
    pub manifest: ProfileManifest,
    /// Pages keyed by page id.
    pub pages: Vec<Page>,
    /// Files at profile root (e.g. root `Images/`).
    pub assets: BTreeMap<String, Vec<u8>>,
}

/// Layout variant for `.streamDeckProfile` archives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileLayout {
    /// Contains `package.json` and `Profiles/{id}.sdProfile/`.
    Wrapped,
    /// Contains `{id}.sdProfile/` at archive root.
    Bare,
}
