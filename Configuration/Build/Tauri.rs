//! # Build/Tauri: Tauri configuration handoff
//!
//! ## What this is
//!
//! Mutates the Tauri configuration for the active tier scheme, sets the
//! package version, and ensures the extension manifest exists before
//! `tauri_build::build()` validates resource paths. The host adapter
//! (`Tauri` for `FileSystem`, `Tauri-Embed` for `Embedded`) and every resource
//! placement come from the `Store::Host` and `Store::Host_Entry` rows in
//! `Knowledge.redb` (the compiled-in defaults when the store is absent), not
//! from a hand-copied map here.
//!
//! ## What it refuses
//!
//! - A dev run: the configuration is left untouched when
//!   `tauri_build::is_dev()` holds.
//! - An unreadable manifest: `Cargo.toml` and the Tauri config are watched and
//!   read as build inputs.

use std::fs::read_to_string;

use serde::Serialize;
use serde_json::Value;

use super::*;

/// Mutate the Tauri configuration for the active tier scheme and set the
/// package version, watching every input the configuration depends on.
pub(super) fn Configure_Tauri(
	Directives:&mut Build,

	Environment:&std::collections::BTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
	if tauri_build::is_dev() {
		return Ok(());
	}

	let Version = Backplane::Environment::Package_Boilerplate(Directives)?;

	Directives.Watch("tauri.conf.json");

	Directives.Watch("tauri.conf.json5");

	let File = if std::path::Path::new("tauri.conf.json5").exists() {
		"tauri.conf.json5"
	} else {
		"tauri.conf.json"
	};

	let Content = read_to_string(File)?;

	let mut Tauri:Value = match json5::from_str(&Content) {
		Ok(Value) => Value,

		Err(_) => serde_json::from_str(&Content)?,
	};

	match Tauri.get_mut("version") {
		Some(Entry) => {
			*Entry = Value::String(Version.clone());
		},

		None => {},
	}

	// -------------------------------------------------------------------
	// TierSchemeAssets gate: mutate tauri.conf.json so that the right
	// frontendDist + bundle.resources are active at build time.
	//
	//  Embedded   → frontendDist: "../Sky/Target"
	//               resources: original small list (only Cocoon-needed
	//               files; everything else baked into the binary via
	//               EmbeddedAssets / asset_resolver).
	//
	//  FileSystem → frontendDist: null
	//               resources: full disk layout (vs/, _astro/, etc.)
	//               so Contents/Resources/ holds the complete tree and
	//               the localhost plugin / vscode-file scheme serve
	//               from disk via the static_root fallback.
	// -------------------------------------------------------------------
	// Priority: process env → .env.Land file → default "Embedded".
	// Reading the file directly guards against a stale shell env (e.g.
	// the previous tier was exported but .env.Land was since updated).
	// This matches the logic in PropagateTierGating which also walks up
	// from CARGO_MANIFEST_DIR to find the env file.
	let TierSchemeAssets = Environment
		.get("TierSchemeAssets")
		.cloned()
		.unwrap_or_else(|| "Embedded".into());

	// The host adapter selected by the tier scheme owns the frontendDist and
	// the resource placements (`Store::Host` / `Store::Host_Entry` rows; the
	// compiled-in defaults when the store is absent).
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Host_Id = match TierSchemeAssets == "FileSystem" {
		true => "Tauri",

		false => "Tauri-Embed",
	};

	let Hosts = match ::Store::Host::Read(Knowledge) {
		Ok(Rows) if !Rows.is_empty() => Rows,

		_ => ::Store::Host::Defaults(),
	};

	let Host_Row = Hosts.iter().find(|Each| Each.Id == Host_Id);

	let Entries = match ::Store::HostEntry::Read(Knowledge) {
		Ok(Rows) if !Rows.is_empty() => Rows,

		_ => ::Store::HostEntry::Defaults(),
	};

	// Patch build.frontendDist from the host row (empty -> null).
	let FrontendDist = match Host_Row.map(|Each| Each.FrontendDist.as_str()) {
		Some(Dist) if !Dist.is_empty() => Value::String(Dist.to_string()),

		_ => Value::Null,
	};

	match Tauri.get_mut("build") {
		Some(Build) => {
			match Build.as_object_mut() {
				Some(B) => {
					B.insert("frontendDist".into(), FrontendDist);
				},

				_ => {},
			}
		},

		None => {},
	}

	// Patch bundle.resources
	match Tauri.get_mut("bundle") {
		Some(Bundle) => {
			// A resource destination named exactly like the executable
			// collides with the binary in `target/<profile>/` because
			// `tauri_build::build()` copies every resource there before
			// cargo links. Derive the collision from the manifest's own
			// binary name and route the resource beside it instead of
			// hardcoding a debug-only exception.
			let BinaryName = Backplane::Environment::Binary_Name(
				std::path::Path::new("Cargo.toml"),
			)
			.unwrap_or_else(|| String::from("Mountain"));

			let WorkbenchRoute = match BinaryName.as_str() {
				"Mountain" => String::from("MountainRoute"),

				_ => BinaryName.clone(),
			};

			// The resource surface is assembled from the host's `Host_Entry`
			// rows (Mode `Disk` only: the embedded tier bakes the rest into
			// the binary). Each placement is one row; a variant that does not
			// emit a shell never names it, and a file nothing generates is
			// never claimed.
			let Variant = M!(std::env::var("Variant") |> Default);

			let mut Resources = serde_json::Map::new();

			for Entry in &Entries {
				if Entry.Host != Host_Id || Entry.Mode != "Disk" {
					continue;
				}

				// A named variant places only its own Sky/Target entry.
				if !Variant.is_empty()
					&& matches!(
						Entry.To.as_str(),
						"Favicon" | "Isolation" | "Manifest.json"
					)
					&& Entry.To != Variant
				{
					continue;
				}

				// The workbench route follows the manifest's binary name.
				let To = match Entry.To.strip_prefix("MountainRoute/") {
					Some(Rest) => format!("{WorkbenchRoute}/{Rest}"),

					None => Entry.To.clone(),
				};

				Resources.insert(Resource_Key(&Entry.From), Value::String(To));
			}

			let Resources = Value::Object(Resources);

			match Bundle.as_object_mut() {
				Some(B) => {
					B.insert("resources".into(), Resources);

					// A debug build is not shipped: a disk image of a dev
					// bundle costs minutes and fails whenever a previous
					// image is still mounted (`hdiutil: couldn't unmount
					// disk4 - Resource busy`). Build the .app only, and
					// leave the DMG to the release profiles.
					if M!(std::env::var("Debug") |> Default) == "true" {
						B.insert("targets".into(), serde_json::json!(["app"]));
					}
				},

				_ => {},
			}
		},

		None => {},
	}

	let mut Serializer = serde_json::Serializer::with_formatter(
		Vec::new(),
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	Tauri.serialize(&mut Serializer)?;

	std::fs::write(File, String::from_utf8(Serializer.into_inner())?)?;

	Ok(())
}

/// The tauri resource key of a repo-relative source address: Tauri resolves
/// resource keys relative to `Element/Mountain`, where `tauri.conf.json`
/// lives.
fn Resource_Key(From:&str) -> String {
	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}

/// Ensure extensions.manifest.json exists before tauri_build::build()
/// validates resource paths. Rest derives the manifest (`Rest server`
/// writes it into its tree from the extensions it placed), and Sky no
/// longer copies it - no JavaScript copying at all. This stub covers the
/// edge case of a direct `cargo build -p Mountain` run without a prior
/// `Rest server`. At runtime LoadFromCache.rs falls back to a live scan when
/// the array is empty.
pub(super) fn Ensure_Extensions_Manifest() {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Entries = match ::Store::HostEntry::Read(Knowledge) {
		Ok(Rows) if !Rows.is_empty() => Rows,

		_ => ::Store::HostEntry::Defaults(),
	};

	let Manifest = Entries
		.iter()
		.find(|Each| {
			Each.Host == "Tauri" && Each.To == "extensions.manifest.json"
		})
		.map(|Each| std::path::PathBuf::from(Resource_Key(&Each.From)))
		.unwrap_or_else(|| {
			std::path::PathBuf::from(
				"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",
			)
		});

	let ExtensionsManifest = Manifest.as_path();

	if ExtensionsManifest.exists() {
		return;
	}

	match ExtensionsManifest.parent() {
		Some(Parent) => {
			let _ = std::fs::create_dir_all(Parent);
		},

		None => {},
	}

	// Write a valid empty CacheBlob - the parser expects
	// { version, count, extensions } not a bare array.
	let _ = std::fs::write(
		ExtensionsManifest,
		r#"{"version":1,"count":0,"extensions":[]}"#,
	);
}
