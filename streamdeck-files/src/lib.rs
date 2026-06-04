//! Read and write Elgato Stream Deck profile and plugin file formats.
//!
//! Both `.streamDeckProfile` and `.streamDeckPlugin` files are ZIP archives.
//! Profiles contain JSON manifests and PNG button images; plugins bundle a
//! `manifest.json`, assets, and native executables.
//!
//! # Example
//!
//! ```no_run
//! use streamdeck_files::profile::StreamDeckProfile;
//!
//! let profile = StreamDeckProfile::from_path("MyProfile.streamDeckProfile".as_ref())?;
//! println!("{}", profile.profile.manifest.name);
//! # Ok::<(), streamdeck_files::StreamDeckError>(())
//! ```

#![warn(missing_docs)]

pub mod archive;
pub mod error;
pub mod plugin;
pub mod profile;

pub use archive::{Archive, ArchiveEntry, ArchivePath};
pub use error::{Result, StreamDeckError};
