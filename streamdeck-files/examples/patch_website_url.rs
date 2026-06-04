//! Rewrite Website action `Settings.path` values in a profile.
//!
//! ```sh
//! cargo run --example patch_website_url -- input.streamDeckProfile output.streamDeckProfile
//! ```

use std::env;
use std::process;

use streamdeck_files::profile::StreamDeckProfile;

fn main() {
    let mut args = env::args().skip(1);
    let input = match args.next() {
        Some(p) => p,
        None => {
            eprintln!(
                "usage: patch_website_url <input.streamDeckProfile> <output.streamDeckProfile>"
            );
            process::exit(1);
        }
    };
    let output = match args.next() {
        Some(p) => p,
        None => {
            eprintln!(
                "usage: patch_website_url <input.streamDeckProfile> <output.streamDeckProfile>"
            );
            process::exit(1);
        }
    };

    let mut profile = StreamDeckProfile::from_path(input.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    let mut patched = 0usize;
    for page in &mut profile.profile.pages {
        for controller in &mut page.manifest.controllers {
            let Some(actions) = controller.actions.as_mut() else {
                continue;
            };
            for action in actions.values_mut() {
                if action.uuid != "com.elgato.streamdeck.system.website" {
                    continue;
                }
                let Some(path) = action.settings.get_mut("path") else {
                    continue;
                };
                if let Some(s) = path.as_str() {
                    *path = serde_json::Value::String(s.replace("127.0.0.1", "localhost"));
                    patched += 1;
                }
            }
        }
    }

    profile.write_to_path(output.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    println!("patched {patched} website action(s) -> {output}");
}
