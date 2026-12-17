//! # Build/Tauri: Tauri configuration handoff
//!
//! ## What this is
//!
//! Mutates the Tauri configuration for the active tier scheme, sets the
//! package version, and ensures the extension manifest exists before
//! `tauri_build::build()` validates resource paths.
//!
//! ## What it refuses
//!
//! - A dev run: the configuration is left untouched when `tauri_build::is_dev()`
//!   holds.
//! - An unreadable manifest: `Cargo.toml` and the Tauri config are watched
//!   and read as build inputs.

use std::fs::read_to_string;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

/// Mutate the Tauri configuration for the active tier scheme and set the
/// package version, watching every input the configuration depends on.
pub(super) fn Configure_Tauri(
	Directives:&mut Build,
	Environment:&std::collections::BTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
	if tauri_build::is_dev() {
		return Ok(());
	}

	Directives.Watch("Cargo.toml");
	Directives.Watch("tauri.conf.json");
	Directives.Watch("tauri.conf.json5");

	let Version = toml::from_str::<Manifest>(&read_to_string("Cargo.toml")?)?
		.package
		.version;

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

	// Patch build.frontendDist
	match Tauri.get_mut("build") {
		Some(Build) => {
			let FrontendDist = if TierSchemeAssets == "FileSystem" {
				Value::Null
			} else {
				Value::String("../Sky/Target".into())
			};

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

			// The resource surface is assembled from what this build
			// decided to produce - never from a list trimmed afterwards.
			// Each tier contributes its own entries, so a variant that does
			// not emit a shell never names it, and a file nothing generates
			// is never claimed.
			let Disk = TierSchemeAssets == "FileSystem";

			let Variant = M!(std::env::var("Variant") |> Default);

			let mut Resources = serde_json::Map::new();

			// Always: the sidecar, the manifest, the product identity and
			// the protocol projection. The app cannot start without them.
			Resources.insert(
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon".into(),
				Value::String(
					"Cocoon/Target/Bootstrap/Implementation/Cocoon".into(),
				),
			);

			Resources.insert(
				"../Rest/Target/Microsoft/VSCode/extensions.manifest.json"
					.into(),
				Value::String("extensions.manifest.json".into()),
			);

			Resources.insert(
				"../Sky/Target/product.json".into(),
				Value::String("product.json".into()),
			);

			Resources.insert(
				"Proto/Vine.proto".into(),
				Value::String(format!("{WorkbenchRoute}/Proto/Vine.proto")),
			);

			Resources.insert(
				"scripts/cocoon/bootstrap-fork.js".into(),
				Value::String("scripts/cocoon/bootstrap-fork.js".into()),
			);

			// Shells: the auxiliary pages the app actually fetches. The
			// workbench itself is one page (`index.html`) whose layout the
			// variant selects, so there are no per-shell directories to
			// name.
			for Name in ["Favicon", "Isolation", "Manifest.json"] {
				if !Variant.is_empty() && Variant != Name {
					continue;
				}

				Resources.insert(
					format!("../Sky/Target/{Name}"),
					Value::String(Name.into()),
				);
			}

			// Disk layout: the served tree and the shell assets beside it.
			if Disk {
				Resources.insert(
					"../Sky/Target/_astro".into(),
					Value::String("_astro".into()),
				);

				Resources.insert(
					"../Sky/Target/index.html".into(),
					Value::String("index.html".into()),
				);

				Resources.insert(
					"../Rest/Target/Microsoft/VSCode/out/vs".into(),
					Value::String("Static/Application/vs".into()),
				);

				Resources.insert(
					"../Rest/Target/Microsoft/VSCode/extensions".into(),
					Value::String("Static/Application/extensions".into()),
				);

				Resources.insert(
					"../Worker/Target/Worker.js".into(),
					Value::String("Worker.js".into()),
				);

				// The desktop workbench loads xterm through
				// `importAMDNodeModule('@xterm/xterm', 'lib/xterm.js')`,
				// which resolves under `node_modules.asar/` - an Electron
				// path this bundle never carried, so the terminal 404ed on
				// `Static/Application/node_modules.asar/@xterm/xterm/lib/
				// xterm.js`. Rest places the package in its own tree
				// (what upstream's `installvscodemodules` did), so the
				// served root is self-contained; map it from there.
				Resources.insert(
					"../Rest/Target/Microsoft/VSCode/node_modules.asar".into(),
					Value::String("Static/Application/node_modules.asar".into()),
				);

				// Rest places the served tree and its extensions directly,
				// so the three legacy Sky-projected paths are no longer
				// expected; the resource map above names Rest's own paths.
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

	Directives.Set("CARGO_PKG_VERSION", &Version);

	Ok(())
}

/// Ensure extensions.manifest.json exists before tauri_build::build()
/// validates resource paths. Rest derives the manifest (`Rest server`
/// writes it into its tree from the extensions it placed), and Sky no
/// longer copies it - no JavaScript copying at all. This stub covers the
/// edge case of a direct `cargo build -p Mountain` run without a prior
/// `Rest server`. At runtime LoadFromCache.rs falls back to a live scan when
/// the array is empty.
pub(super) fn Ensure_Extensions_Manifest() {
	let ExtensionsManifest = std::path::Path::new(
		"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",
	);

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
