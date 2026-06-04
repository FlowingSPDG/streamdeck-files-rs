# streamdeck-files-rs

Rust library for reading and writing Elgato Stream Deck **profile** and **plugin** archives.

Both `.streamDeckProfile` and `.streamDeckPlugin` files are ZIP archives that contain JSON manifests, PNG images, and (for plugins) executables or scripts.

## Crates

| Crate | Description |
|-------|-------------|
| [`streamdeck-files`](streamdeck-files/) | Main API |

## Supported formats

### Profiles (`.streamDeckProfile`)

- **Wrapped** (newer exports): `package.json` + `Profiles/{uuid}.sdProfile/`
- **Bare** (older exports): `{uuid}.sdProfile/` at the archive root

Each `.sdProfile` bundle contains a root `manifest.json`, a `Profiles/{pageId}/manifest.json` per page, and optional `Images/` assets.

### Plugins (`.streamDeckPlugin`)

A single `{bundleId}.sdPlugin/` directory inside the ZIP, including `manifest.json` (SDK schema), assets, and native binaries. Windows-built archives may use `\` path separators; this crate normalizes paths to `/` on read.

## Usage

```rust
use streamdeck_files::profile::StreamDeckProfile;

let profile = StreamDeckProfile::from_path("MyProfile.streamDeckProfile".as_ref())?;
println!("{}", profile.profile.manifest.name);

let mut buf = Vec::new();
profile.write(&mut buf)?;
```

```rust
use streamdeck_files::plugin::StreamDeckPlugin;

let plugin = StreamDeckPlugin::from_path("MyPlugin.streamDeckPlugin".as_ref())?;
println!("{}", plugin.manifest().name);
```

Action `Settings` are stored as `serde_json::Value` so plugin-specific fields round-trip without a typed schema.

## Examples

**Inspect** a profile (device model, pages, button counts, plugins):

```sh
cargo run --example inspect_profile -- ./MyProfile.streamDeckProfile
```

**Replace** a string everywhere in manifests/settings and save a new file:

```sh
cargo run --example replace_in_profile -- \
  in.streamDeckProfile out.streamDeckProfile "old-text" "new-text"
```

Legacy shortcuts (same crate):

```sh
cargo run --example read_profile -- ./MyProfile.streamDeckProfile
cargo run --example patch_website_url -- in.streamDeckProfile out.streamDeckProfile
```

## Integration tests with local fixtures

Tests that use real Stream Deck exports are skipped when fixtures are missing. Point to your Downloads folder (or any directory containing the files):

```sh
export STREAMDECK_FIXTURE_DIR="$HOME/Downloads"
cargo test
```

Expected fixture file names:

- `2026060_ZETA_GateBall.streamDeckProfile`
- `Default Profile.streamDeckProfile`
- `dev.flowingspdg.vmix.streamDeckPlugin`

## License

MIT
