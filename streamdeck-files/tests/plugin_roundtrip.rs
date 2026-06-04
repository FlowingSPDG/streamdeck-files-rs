mod common;

use std::collections::BTreeMap;
use std::io::Cursor;

use streamdeck_files::plugin::StreamDeckPlugin;
use streamdeck_files::Archive;

#[test]
fn vmix_plugin_roundtrip_bytes() {
    let Some(path) = common::require_fixture("dev.flowingspdg.vmix.streamDeckPlugin") else {
        return;
    };

    let original = std::fs::read(&path).unwrap();
    let plugin = StreamDeckPlugin::from_path(&path).unwrap();
    assert_eq!(plugin.bundle.id.0, "dev.flowingspdg.vmix");
    assert!(!plugin.manifest().actions.is_empty());

    let mut buf = Vec::new();
    plugin.write(Cursor::new(&mut buf)).unwrap();

    // File entries (paths + bytes) must match; ZIP container bytes may differ.
    let original_archive = Archive::from_reader(Cursor::new(&original)).unwrap();
    let new_archive = Archive::from_reader(Cursor::new(&buf)).unwrap();

    let original_files = file_map(&original_archive);
    let new_files = file_map(&new_archive);
    assert_eq!(original_files, new_files);
}

fn file_map(archive: &Archive) -> BTreeMap<String, Vec<u8>> {
    let mut map = BTreeMap::new();
    for (path, entry) in archive.entries() {
        if entry.is_dir {
            continue;
        }
        map.insert(path.as_str().replace('\\', "/"), entry.data.clone());
    }
    map
}
