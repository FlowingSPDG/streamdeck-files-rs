//! Replace a string throughout a profile and save a new `.streamDeckProfile`.
//!
//! Replaces text in manifest fields, action `Settings` JSON, and UTF-8 asset files.
//! Binary files (e.g. PNG) are left unchanged unless they happen to be valid UTF-8.
//!
//! ```sh
//! cargo run --example replace_in_profile -- \
//!   input.streamDeckProfile output.streamDeckProfile "127.0.0.1" "localhost"
//! ```

mod support {
    pub mod replace {
        include!("support/replace.rs");
    }
}

use std::env;
use std::process;

use streamdeck_files::profile::StreamDeckProfile;

use support::replace::replace_in_profile;

fn main() {
    let mut args = env::args().skip(1);
    let input = match args.next() {
        Some(p) => p,
        None => usage_and_exit(),
    };
    let output = match args.next() {
        Some(p) => p,
        None => usage_and_exit(),
    };
    let from = match args.next() {
        Some(s) => s,
        None => usage_and_exit(),
    };
    let to = match args.next() {
        Some(s) => s,
        None => usage_and_exit(),
    };
    if args.next().is_some() {
        usage_and_exit();
    }

    if from.is_empty() {
        eprintln!("error: search string must not be empty");
        process::exit(1);
    }

    let mut profile = StreamDeckProfile::from_path(input.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    let stats = replace_in_profile(&mut profile, &from, &to);

    profile.write_to_path(output.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    println!("saved: {output}");
    println!("replacements: {}", stats.total());
    println!("  manifest fields: {}", stats.manifest_fields);
    println!("  settings JSON:   {}", stats.settings_values);
    println!("  text assets:     {}", stats.text_assets);
    println!("  extra zip entries: {}", stats.extra_entries);
    println!("\"{from}\" -> \"{to}\"");
}

fn usage_and_exit() -> ! {
    eprintln!(
        "usage: replace_in_profile <input.streamDeckProfile> <output.streamDeckProfile> <from> <to>"
    );
    process::exit(1);
}
