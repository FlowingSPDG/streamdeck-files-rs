//! Alias for [`inspect_profile`](inspect_profile.rs) (short summary).
//!
//! Prefer `inspect_profile` for full device/plugin/button details.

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
            eprintln!("usage: read_profile <path.streamDeckProfile>");
            eprintln!("tip: use `inspect_profile` for the same detailed output");
            process::exit(1);
        }
    };

    let profile = StreamDeckProfile::from_path(path.as_ref()).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    print_report(&path, &build_report(&profile));
}
