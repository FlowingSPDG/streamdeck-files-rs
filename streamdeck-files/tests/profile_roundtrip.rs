mod common;

use std::io::Cursor;

use streamdeck_files::profile::{GridCoord, PageId, StreamDeckProfile};

#[test]
fn gateball_profile_roundtrip_semantic() {
    let Some(path) = common::require_fixture("2026060_ZETA_GateBall.streamDeckProfile") else {
        return;
    };

    let original = std::fs::read(&path).unwrap();
    let profile = StreamDeckProfile::from_path(&path).unwrap();

    assert!(profile.package.is_some());
    assert_eq!(profile.profile.manifest.name, "2026060_ZETA_GateBall");
    assert_eq!(profile.profile.pages.len(), 3);

    let page_id = profile
        .profile
        .pages
        .iter()
        .find(|p| {
            p.manifest
                .controllers
                .iter()
                .any(|c| c.actions.as_ref().is_some_and(|a| !a.is_empty()))
        })
        .map(|p| p.id.clone())
        .expect("page with actions");
    let action = profile
        .get_action(&page_id, GridCoord { col: 0, row: 0 })
        .expect("cam1 action");
    assert_eq!(action.uuid, "com.elgato.streamdeck.system.website");

    let mut buf = Vec::new();
    profile.write(Cursor::new(&mut buf)).unwrap();

    let reparsed = StreamDeckProfile::from_reader(Cursor::new(&buf)).unwrap();
    assert_eq!(profile.profile.manifest, reparsed.profile.manifest);
    assert_eq!(profile.profile.pages.len(), reparsed.profile.pages.len());

    // Re-serialized output should be a valid profile; size within reason of original.
    assert!(buf.len() > 1000);
    assert!(original.len() > 1000);
}

#[test]
fn default_bare_profile_preserves_bak() {
    let Some(path) = common::require_fixture("Default Profile.streamDeckProfile") else {
        return;
    };

    let profile = StreamDeckProfile::from_path(&path).unwrap();
    assert!(profile.package.is_none());

    let has_bak = profile
        .profile
        .assets
        .keys()
        .any(|k| k.ends_with("manifest.json.bak"));
    assert!(has_bak, "expected manifest.json.bak in profile assets");

    let mut buf = Vec::new();
    profile
        .write(Cursor::new(&mut buf))
        .expect("write bare profile");
    let reparsed = StreamDeckProfile::from_reader(Cursor::new(&buf)).unwrap();
    assert!(reparsed.profile.assets.contains_key("manifest.json.bak"));
}

#[test]
fn synthetic_wrapped_profile() {
    use serde_json::json;
    use streamdeck_files::profile::{
        Action, Controller, DeviceInfo, PackageMetadata, Page, PageManifest, PagesInfo, ProfileId,
        ProfileManifest, SdProfile,
    };
    use uuid::Uuid;

    let page_id = "11111111-1111-1111-1111-111111111111";
    let profile_id = "22222222-2222-2222-2222-222222222222";

    let action = Action {
        action_id: Uuid::new_v4(),
        linked_title: false,
        name: "Test".into(),
        plugin: None,
        resources: None,
        settings: json!({"text": "hello"}),
        state: 0,
        states: vec![],
        uuid: "com.elgato.streamdeck.system.text".into(),
        extra: Default::default(),
    };

    let mut actions = std::collections::BTreeMap::new();
    actions.insert("0,0".into(), action);

    let profile = StreamDeckProfile {
        package: Some(PackageMetadata {
            app_version: "7.0.0".into(),
            device_model: "20GBD9901".into(),
            device_settings: None,
            format_version: 1,
            os_type: "mac".into(),
            os_version: None,
            required_plugins: vec![],
            extra: Default::default(),
        }),
        profile: SdProfile {
            id: ProfileId(profile_id.into()),
            manifest: ProfileManifest {
                device: DeviceInfo {
                    model: "20GBD9901".into(),
                    uuid: String::new(),
                    extra: Default::default(),
                },
                name: "Synthetic".into(),
                pages: PagesInfo {
                    current: page_id.into(),
                    default: None,
                    pages: vec![page_id.into()],
                    extra: Default::default(),
                },
                version: "3.0".into(),
                extra: Default::default(),
            },
            pages: vec![Page {
                id: PageId(page_id.into()),
                manifest: PageManifest {
                    controllers: vec![Controller {
                        controller_type: "Keypad".into(),
                        actions: Some(actions),
                        extra: Default::default(),
                    }],
                    icon: String::new(),
                    name: String::new(),
                    extra: Default::default(),
                },
                assets: Default::default(),
            }],
            assets: Default::default(),
        },
        extra_entries: Default::default(),
    };

    let mut buf = Vec::new();
    profile.write(Cursor::new(&mut buf)).unwrap();
    let reparsed = StreamDeckProfile::from_reader(Cursor::new(&buf)).unwrap();
    assert_eq!(reparsed.profile.manifest.name, "Synthetic");
}
