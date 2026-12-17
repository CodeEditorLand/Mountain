//! # Build: Mountain's build script
//!
//! ## What this is
//!
//! Runs before the crate compiles. It emits the editor model from the `Editor`
//! plan in `Knowledge.redb`, generates the Vine proto bindings, propagates
//! build-time sentinels - profile, PostHog, tier gating - into the environment,
//! writes the tier defaults and tier features, ensures the extension manifest
//! exists, and finishes by handing the Tauri configuration to
//! `tauri_build::build()`.
//!
//! ## What it refuses
//!
//! - A stale rebuild: every input is declared with `rerun-if-changed` -
//!   `Knowledge.redb`, `Cargo.toml`, `tauri.conf.json`, `tauri.conf.json5` and
//!   `Proto/Vine.proto` - so a change to any of them re-runs the script instead
//!   of leaving old generated output in place.
//! - A missing manifest at build time: the extension manifest is ensured to
//!   exist before `tauri_build::build()` is reached.
//! - An undeclared tier feature: emission is gated on `IsDeclaredTierFeature`,
//!   so a feature name outside the declared set is not written into the
//!   environment.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

use std::{collections::BTreeSet, fs::read_to_string};

use Backplane::Build::Build;

#[macro_use]
#[path = "Source/Template.rs"]
mod Template;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

// ===========================================================================
// Editor model: the `Editor` plan is a record in `Knowledge.redb` (no JSON
// file). This script validates it and emits the macro invocation into
// `OUT_DIR`, so `Source/Editor/Model.rs` is ordinary generated Rust and the
// consumer never reads the plan by itself.
//
// The schema check happens here rather than in the macro so a stale plan
// fails with the file name and the version it declared, which is the
// message a reader needs. The macro re-checks the version because it must
// also be safe when a caller feeds it a literal directly.
// ===========================================================================

fn EmitEditorModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Plans = Store::Plan::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Plan = Plans
		.iter()
		.find(|Each| Each.Id == "Editor")
		.ok_or("plan `Editor` is absent from Knowledge.redb")?;

	// The schema check and the expansion are one call, because both are
	// decisions about the plan rather than about building. They live in the
	// consumer library where a test exercises them; this script knows only
	// where the plan is and where the output goes.
	let Model = Macro::Plan(&Plan.Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("EditorModel.rs", &format!("{Model}\n"))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

// ===========================================================================
// Track model: `Macro::Track` reads the dispatcher and its domain modules and
// emits the registration table and the derived evidence into `OUT_DIR`. The
// source stays the only authority - there is no frozen copy to go stale - and
// the directory watch means a change to any domain module re-derives it.
// ===========================================================================

// ===========================================================================
// Protocol authority: Vine owns `Proto/Vine.proto`. Mountain ships a copy as a
// bundle resource, so a copy that drifts is a second protocol definition. The
// check runs only when the sibling checkout is present, because a standalone
// Mountain checkout is a supported build and a monorepo-only invariant must not
// break it.
// ===========================================================================

fn VerifyProtocolAuthority(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Local = std::path::Path::new("Proto/Vine.proto");

	let Owner = std::path::Path::new("../Vine/Proto/Vine.proto");

	match Owner.exists() {
		true => {},

		false => {
			Directives.Warn(
				"Vine is not checked out beside Mountain; `Proto/Vine.proto` \
				 was not verified against its owner",
			);

			return Ok(());
		},
	}

	match std::fs::read(Local)? == std::fs::read(Owner)? {
		true => {
			// The authoritative schema is a rebuild input: a change to Vine's
			// copy must re-run the comparison, not wait for another trigger.
			Directives.Watch("../Vine/Proto/Vine.proto");

			Ok(())
		},

		false => {
			Err("`Proto/Vine.proto` differs from `../Vine/Proto/Vine.proto`: \
			     Vine owns the schema and Mountain ships a copy. Copy the \
			     owner's bytes instead of editing the copy here."
				.into())
		},
	}
}

fn EmitTrackModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest.rs");
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest");

	let RootDirectory = std::env::var("CARGO_MANIFEST_DIR")?;

	let Root = std::path::Path::new(&RootDirectory);

	let Model = Macro::Track::Emit::Fn(Root)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Every file the derivation read is a rebuild input. A derivation that
	// reads a file it does not declare is a stale model waiting for a rebuild
	// that never comes.
	for Each in &Model.Input {
		Directives.Watch(Each);
	}

	// Rewrite only when the bytes change: touching the file forces every
	// consumer to rebuild for a model that is identical.
	Store::Emit::Out("TrackModel.rs", &format!("{}\n", Model.Text))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

fn EmitCommandRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Command::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Command_Registry(&Rows)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Commands.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

fn EmitCfgFlags(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	// cfg comes from the rails in Knowledge.redb, read read-only (SingleWriter
	// mode).
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Rails = Store::Rail::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Subscriptions = Store::Subscription::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Resolve the rails from the active selection at build time: the stored
	// rows are a cache, the selection is the input.
	let Active = Store::Selection::Active(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Capabilities = M!(Store::Capability::Read(Knowledge) |> Default);

	let Compositions = M!(Store::Composition::Read(Knowledge) |> Default);

	let Routes = M!(Store::Route::Read(Knowledge) |> Default);

	let Rails = Store::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active.Composition,
		&Rails,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	.0;

	// The flags are a function of the rows, so the question is a tracked query
	// in the store's graph rather than two reads and a call here. The capture
	// is the input; `Emit::Cfg_Flags_From` stays the one implementation.
	let Database = Store::Query::Database::Store::default();

	let Input = Store::Query::Tables::Struct::new(
		&Database,
		Rails,
		Subscriptions,
		Vec::new(),
	);

	let CfgText = Store::Query::Cfg::Fn(&Database, Input);

	// Parse each cfg directive form into its set, then merge the sets into
	// the build record.
	let (Checks, Values) = Backplane::Cfg::Cfg::Parse_Directives(&CfgText)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	for Name in Checks.Names() {
		Directives.Check(Name);
	}

	Directives.From_Cfg(&Values);

	Ok(())
}

fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Rows = Vec::new();

	let mut Capabilities = Vec::new();

	let mut Rails = Vec::new();

	if Knowledge.is_file() {
		Rows = Store::Route::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		Capabilities = Store::Capability::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		// The rails are the one reduced source for the active selection.
		let Existing = M!(Store::Rail::Read(Knowledge) |> Default);

		let Active = Store::Selection::Active(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		let Compositions = Store::Composition::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		Rails = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Rows,
			&Active.Composition,
			&Existing,
		)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
		.0;
	}

	let Text =
		Store::Emit::Route_Registration_For(&Rails, &Rows, &Capabilities)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Routes.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

fn EmitTerminals(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Terminal::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Terminal_Registry(&Rows)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Terminals.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

// ===========================================================================
// Notice: Mountain waits for Sky/Pages. The build polls the store and refuses
// naming the missing artefact, so a Mountain build cannot silently run on a
// tree Sky has not published yet.
// ===========================================================================

fn VerifyNotice() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Needs = [Store::Poll::Need { From:"Sky", Kind:"Pages", Variant:"" }];

	let Readiness = Store::Poll::Fn(Knowledge, &Needs)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	if !Readiness.Ready {
		return Err(format!(
			"Mountain waits for: {}",
			Readiness.Waiting.join(", ")
		)
		.into());
	}

	Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	let (Environment, Discovered) =
		Backplane::Environment::Resolve(&mut Directives);

	PrewarmEnvironment(&mut Directives, &Environment, &Discovered)?;

	EmitEditorModel(&mut Directives)?;

	EmitTrackModel(&mut Directives)?;

	EmitCfgFlags(&mut Directives)?;

	EmitCommandRegistry(&mut Directives)?;

	EmitRouteRegistration(&mut Directives)?;

	EmitTerminals(&mut Directives)?;

	VerifyProtocolAuthority(&mut Directives)?;

	VerifyNotice()?;

	Configure_Tauri(&mut Directives, &Environment)?;

	Directives.Watch("Proto/Vine.proto");

	Backplane::Environment::Emit_Tiers(
		&mut Directives,
		&Environment,
		&Backplane::Environment::Declared_Features(std::path::Path::new(
			"Cargo.toml",
		)),
	);

	Backplane::Environment::Emit_Profile(&mut Directives, &Environment);

	Backplane::Environment::Emit_PostHog(&mut Directives, &Environment);

	Directives.Validate()?;

	for Line in Directives.Lines() {
		println!("{Line}");
	}

	Ensure_Extensions_Manifest();

	// Skip resource-path validation when generating docs or in dev mode.
	// tauri_build::build() checks that every [[bundle.resources]] path exists,
	// but Sky assets (vs/, bootstrap-meta.js etc.) are only present after a
	// full Astro build (run by beforeDevCommand / beforeBuildCommand).
	// Package.sh sets CARGO_BUILDING_DOCS=1 for doc builds; dev mode also
	// skips because the Sky build hasn't executed yet.
	if std::env::var("CARGO_BUILDING_DOCS").is_err() && !tauri_build::is_dev() {
		tauri_build::build();
	}

	Ok(())
}

/// Mutate the Tauri configuration for the active tier scheme and set the
/// package version, watching every input the configuration depends on.
fn Configure_Tauri(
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
		serde_json::ser::PrettyFormatter::with_indent(b"	"),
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
fn Ensure_Extensions_Manifest() {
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

fn PrewarmEnvironment(
	Directives:&mut Build,
	Environment:&std::collections::BTreeMap<String, String>,
	Discovered:&BTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	for (Key, Value) in Backplane::Environment::Prewarm_Rows(Environment, Discovered)
	{
		Directives.Set(&Key, &Value);
		Directives.Watch_Env(&Key);
	}

	let Text = Backplane::Environment::Prewarm_Text(Environment, Discovered);

	Store::Emit::Out("Environment.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}
