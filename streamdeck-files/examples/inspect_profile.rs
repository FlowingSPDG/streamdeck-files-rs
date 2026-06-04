//! Inspect a `.streamDeckProfile`: device model, plugins, button counts, and more.
//!
//! ```sh
//! cargo run --example inspect_profile -- /path/to/profile.streamDeckProfile
//! ```

mod support {
    pub mod report {
        include!("support/report.rs");
    }
}

use std::env;
use std::process;

use streamdeck_files::profile::StreamDeckProfile;

use support::report::{build_report, print_report};

fn main() {
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: inspect_profile <path.streamDeckProfile>");
            eprintln!();
            eprintln!("Reads a Stream Deck profile archive and prints:");
            eprintln!("  - profile / device metadata");
            eprintln!("  - page and button counts");
            eprintln!("  - plugins referenced by actions and package.json");
            process::exit(1);
        }
    };

    let profile = StreamDeckProfile::from_path(path.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    let report = build_report(&profile);
    print_report(&path, &report);
}
