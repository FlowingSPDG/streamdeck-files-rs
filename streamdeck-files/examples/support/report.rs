// Shared profile inspection helpers for examples.

use std::collections::BTreeSet;

use serde_json::Value;
use streamdeck_files::profile::{Action, StreamDeckProfile};

/// Aggregated statistics for a profile.
#[derive(Debug, Default)]
pub struct ProfileReport {
    pub profile_name: String,
    pub profile_id: String,
    pub manifest_version: String,
    pub device_model: String,
    pub device_model_label: String,
    pub device_uuid: String,
    pub pages_listed: Vec<String>,
    pub pages_on_disk: usize,
    pub current_page: String,
    pub default_page: Option<String>,
    pub export_app_version: Option<String>,
    pub export_os: Option<String>,
    pub export_device_model: Option<String>,
    pub required_plugins: Vec<String>,
    pub plugins_used: BTreeSet<String>,
    pub action_uuids: BTreeSet<String>,
    pub total_buttons: usize,
    pub buttons_by_page: Vec<(String, usize)>,
    pub image_assets: usize,
}

/// Builds a report from a loaded profile.
pub fn build_report(profile: &StreamDeckProfile) -> ProfileReport {
    let mut report = ProfileReport {
        profile_name: profile.profile.manifest.name.clone(),
        profile_id: profile.profile.id.0.clone(),
        manifest_version: profile.profile.manifest.version.clone(),
        device_model: profile.profile.manifest.device.model.clone(),
        device_model_label: device_model_label(&profile.profile.manifest.device.model),
        device_uuid: profile.profile.manifest.device.uuid.clone(),
        pages_listed: profile.profile.manifest.pages.pages.clone(),
        pages_on_disk: profile.profile.pages.len(),
        current_page: profile.profile.manifest.pages.current.clone(),
        default_page: profile.profile.manifest.pages.default.clone(),
        ..Default::default()
    };

    if let Some(pkg) = &profile.package {
        report.export_app_version = Some(pkg.app_version.clone());
        report.export_os = Some(format!(
            "{} {}",
            pkg.os_type,
            pkg.os_version.as_deref().unwrap_or("")
        )
        .trim()
        .to_string());
        report.export_device_model = Some(pkg.device_model.clone());
        report.required_plugins = pkg.required_plugins.clone();
        for id in &pkg.required_plugins {
            report.plugins_used.insert(id.clone());
        }
    }

    for page in &profile.profile.pages {
        let mut page_buttons = 0usize;
        for controller in &page.manifest.controllers {
            if let Some(actions) = &controller.actions {
                page_buttons += actions.len();
                for action in actions.values() {
                    collect_action(&mut report, action);
                }
            }
        }
        report.total_buttons += page_buttons;
        report
            .buttons_by_page
            .push((page.id.0.clone(), page_buttons));
        report.image_assets += page
            .assets
            .keys()
            .filter(|k| k.ends_with(".png") || k.ends_with(".jpg"))
            .count();
    }

    report.image_assets += profile
        .profile
        .assets
        .keys()
        .filter(|k| k.ends_with(".png") || k.ends_with(".jpg"))
        .count();

    report
}

fn collect_action(report: &mut ProfileReport, action: &Action) {
    report.action_uuids.insert(action.uuid.clone());
    if let Some(plugin) = &action.plugin {
        report.plugins_used.insert(plugin.uuid.clone());
    }
    collect_plugins_from_value(&mut report.plugins_used, &action.settings);
}

fn collect_plugins_from_value(plugins: &mut BTreeSet<String>, value: &Value) {
    match value {
        Value::String(s) if s.contains('.') && !s.contains(' ') && s.len() > 3 => {
            if s.starts_with("com.") {
                plugins.insert(s.clone());
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_plugins_from_value(plugins, item);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if key.eq_ignore_ascii_case("pluginuuid") || key.eq_ignore_ascii_case("uuid") {
                    if let Value::String(s) = item {
                        if s.starts_with("com.") {
                            plugins.insert(s.clone());
                        }
                    }
                }
                collect_plugins_from_value(plugins, item);
            }
        }
        _ => {}
    }
}

fn device_model_label(model: &str) -> String {
    match model {
        "20GBD9901" => "Stream Deck (15 keys)",
        "20GAT9901" => "Stream Deck Mini (6 keys)",
        "20GAV9901" => "Stream Deck XL (32 keys)",
        "20GBA9901" => "Stream Deck + (8 keys + 4 dials)",
        "20GAA9901" | "20GAA9902" => "Stream Deck + / variant",
        "20GBA9902" => "Stream Deck + (MK.2)",
        other => return format!("unknown ({other})"),
    }
    .to_string()
}

/// Prints a human-readable report to stdout.
pub fn print_report(path: &str, report: &ProfileReport) {
    println!("=== Stream Deck Profile ===");
    println!("file:              {path}");
    println!();
    println!("--- Profile ---");
    println!("name:              {}", report.profile_name);
    println!("profile id:        {}", report.profile_id);
    println!("manifest version:  {}", report.manifest_version);
    println!();
    println!("--- Device ---");
    println!("model code:        {}", report.device_model);
    println!("model:             {}", report.device_model_label);
    if !report.device_uuid.is_empty() {
        println!("device uuid:       {}", report.device_uuid);
    }
    println!();
    println!("--- Pages ---");
    println!("folders on disk:   {}", report.pages_on_disk);
    println!("listed in manifest:{}", report.pages_listed.len());
    println!("current page id:   {}", report.current_page);
    if let Some(default) = &report.default_page {
        println!("default page id:   {default}");
    }
    for (page_id, count) in &report.buttons_by_page {
        println!("  {page_id}: {count} button(s)");
    }
    println!();
    println!("--- Actions ---");
    println!("total buttons:     {}", report.total_buttons);
    println!("image assets:      {}", report.image_assets);
    println!();
    println!("--- Plugins ---");
    if let Some(app) = &report.export_app_version {
        println!("exported by app:   {app}");
    }
    if let Some(os) = &report.export_os {
        if !os.is_empty() {
            println!("exported on:       {os}");
        }
    }
    if let Some(model) = &report.export_device_model {
        println!("export device:     {model}");
    }
    if !report.required_plugins.is_empty() {
        println!("required plugins (package.json):");
        for id in &report.required_plugins {
            println!("  - {id}");
        }
    }
    println!("plugins / action sources in use ({}):", report.plugins_used.len());
    for id in &report.plugins_used {
        println!("  - {id}");
    }
    println!();
    println!("action UUIDs ({}):", report.action_uuids.len());
    for id in &report.action_uuids {
        println!("  - {id}");
    }
}
