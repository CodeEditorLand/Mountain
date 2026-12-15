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

use std::fs::read_to_string;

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

fn EmitEditorModel() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Store::Emit::Rerun(&Knowledge.to_string_lossy());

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

fn VerifyProtocolAuthority() -> Result<(), Box<dyn std::error::Error>> {
	let Local = std::path::Path::new("Proto/Vine.proto");

	let Owner = std::path::Path::new("../Vine/Proto/Vine.proto");

	match Owner.exists() {
		true => {},

		false => {
			println!(
				"cargo:warning=Vine is not checked out beside Mountain; \
				 `Proto/Vine.proto` was not verified against its owner"
			);

			return Ok(());
		},
	}

	match std::fs::read(Local)? == std::fs::read(Owner)? {
		true => {
			// The authoritative schema is a rebuild input: a change to Vine's
			// copy must re-run the comparison, not wait for another trigger.
			println!("cargo:rerun-if-changed=../Vine/Proto/Vine.proto");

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

fn EmitTrackModel() -> Result<(), Box<dyn std::error::Error>> {
	println!(
		"cargo:rerun-if-changed=Source/Track/Effect/CreateEffectForRequest.rs"
	);

	println!(
		"cargo:rerun-if-changed=Source/Track/Effect/CreateEffectForRequest"
	);

	let RootDirectory = std::env::var("CARGO_MANIFEST_DIR")?;

	let Root = std::path::Path::new(&RootDirectory);

	let Model = Macro::Track::Emit::Fn(Root)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Every file the derivation read is a rebuild input. A derivation that
	// reads a file it does not declare is a stale model waiting for a rebuild
	// that never comes.
	for Each in &Model.Input {
		Store::Emit::Rerun(Each);
	}

	// Rewrite only when the bytes change: touching the file forces every
	// consumer to rebuild for a model that is identical.
	Store::Emit::Out("TrackModel.rs", &format!("{}\n", Model.Text))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

fn EmitCommandRegistry() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Store::Emit::Rerun(&Knowledge.to_string_lossy());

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

fn EmitCfgFlags() -> Result<(), Box<dyn std::error::Error>> {
	// cfg comes from the rails in Knowledge.redb, read read-only (SingleWriter
	// mode).
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Store::Emit::Rerun(&Knowledge.to_string_lossy());

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Rails = Store::Rail::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Subscriptions = Store::Subscription::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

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

	print!("{}", Store::Query::Cfg::Fn(&Database, Input));

	Ok(())
}

fn EmitRouteRegistration() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Store::Emit::Rerun(&Knowledge.to_string_lossy());

	let mut Rows = Vec::new();

	let mut Capabilities = Vec::new();

	let mut Composition = Store::Composition::Type {
		Id:String::from("Desktop+Sky"),

		Capabilities:vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		],
	};

	if Knowledge.is_file() {
		Rows = Store::Route::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		Capabilities = Store::Capability::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;
	}

	let Text =
		Store::Emit::Route_Registration_For(&Composition, &Rows, &Capabilities)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Routes.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

fn EmitTerminals() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Store::Emit::Rerun(&Knowledge.to_string_lossy());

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

	let Needs = [Store::Poll::Need {
		From:"Sky",

		Kind:"Pages",

		Variant:"",
	}];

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
	EmitEditorModel()?;

	EmitTrackModel()?;

	EmitCfgFlags()?;

	EmitCommandRegistry()?;

	EmitRouteRegistration()?;

	EmitTerminals()?;

	VerifyProtocolAuthority()?;

	VerifyNotice()?;

	if !tauri_build::is_dev() {
		println!("cargo:rerun-if-changed=Cargo.toml");

		println!("cargo:rerun-if-changed=tauri.conf.json");

		println!("cargo:rerun-if-changed=tauri.conf.json5");

		let Version =
			toml::from_str::<Manifest>(&read_to_string("Cargo.toml")?)?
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

		// ---------------------------------------------------------------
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
		// ---------------------------------------------------------------
		// Priority: process env → .env.Land file → default "Embedded".
		// Reading the file directly guards against a stale shell env (e.g.
		// the previous tier was exported but .env.Land was since updated).
		// This matches the logic in PropagateTierGating which also walks up
		// from CARGO_MANIFEST_DIR to find the env file.
		let TierSchemeAssets = std::env::var("TierSchemeAssets")
			.unwrap_or_else(|_| {
				ReadTierValueFromEnvironmentFile("TierSchemeAssets")
					.unwrap_or_else(|| "Embedded".into())
			});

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
				// A debug build copies resources next to the binary, so a
				// destination named exactly like the executable - `Mountain` -
				// lands on the path cargo links to, and the build dies with
				// "failed to remove file .../Target/debug/Mountain". The route
				// directory is the only side that can move: Cargo.toml fixes
				// the binary name and cannot be env-driven. Release bundles put
				// resources under Contents/Resources/, so they are unaffected
				// and keep the name the runtime asks for.
				let WorkbenchRoute =
					if std::env::var("Debug").unwrap_or_default() == "true" {
						"MountainRoute"
					} else {
						"Mountain"
					};

				// The resource surface is assembled from what this build
				// decided to produce - never from a list trimmed afterwards.
				// Each tier contributes its own entries, so a variant that does
				// not emit a shell never names it, and a file nothing generates
				// is never claimed.
				let Disk = TierSchemeAssets == "FileSystem";

				let Variant = std::env::var("Variant").unwrap_or_default();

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
					"../Rest/Target/Microsoft/VSCode/extensions.manifest.json".into(),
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

					// A FileSystem bundle is served from disk, so `tauri_build`
					// requires every one of these paths to exist. Three of them
					// name something no component produces today - the served
					// tree and its extensions were projected by Output, and
					// `Worker.js` was copied by Sky - so the failure arrives as
					// a resource-path error that names none of that. Name it
					// here instead of letting the validator be the first thing
					// to speak.
					for Each in [
						"../Sky/Target/Static/Application/vs",
						"../Sky/Target/Static/Application/extensions",
						"../Sky/Target/Worker.js",
					] {
						if !std::path::Path::new(Each).exists() {
							println!(
								"cargo:warning=FileSystem resource {} is \
								 absent: no component produces it",
								Each
							);
						}
					}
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
						if std::env::var("Debug").unwrap_or_default() == "true"
						{
							B.insert(
								"targets".into(),
								serde_json::json!(["app"]),
							);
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

		println!("cargo:rustc-env=CARGO_PKG_VERSION={}", Version);
	}

	println!("cargo:rerun-if-changed=Proto/Vine.proto");

	PropagateTierGating();

	PropagateProfileSentinel();

	PropagatePostHogSentinel();

	// Ensure extensions.manifest.json exists before tauri_build::build()
	// validates resource paths. Rest derives the manifest (`Rest server`
	// writes it into its tree from the extensions it placed), and Sky no
	// longer copies it - no JavaScript copying at all. This stub covers the
	// edge case of a direct `cargo build -p Mountain` run without a prior
	// `Rest server`.
	// At runtime LoadFromCache.rs falls back to a live scan when the array
	// is empty.
	let ExtensionsManifest =
		std::path::Path::new("../Rest/Target/Microsoft/VSCode/extensions.manifest.json");

	if !ExtensionsManifest.exists() {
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

// ===========================================================================
// Profile sentinel: Build.sh exports `Browser=true` / `Mountain=true` /
// `Electron=true` / `Bundle` / `Compiler` / `Profile` into the shell
// that invokes cargo. These shell env vars don't survive to the resulting
// binary; only `cargo:rustc-env` does. Bake a PascalCase Land env set
// (`Profile`, `Pack`, `Bundle`, `Compiler`) into the binary so
// `option_env!("Profile")` resolves after launch without depending on
// the shell the user runs the binary from. Legacy `LAND_*` names were
// retired in the 2026-04-29 PascalCase migration.
//
// Follow-up to playbook item #3 - previously the sentinel logged
// `Active profile=unknown` because it ran `std::env::var` at runtime.
// ===========================================================================

fn PropagateProfileSentinel() {
	let Browser = std::env::var("Browser").unwrap_or_default();

	let MountainProfile = std::env::var("Mountain").unwrap_or_default();

	let Electron = std::env::var("Electron").unwrap_or_default();

	let Bundle = std::env::var("Bundle").unwrap_or_default();

	let Compiler = std::env::var("Compiler").unwrap_or_default();

	// rerun on any of these changing so incremental builds pick up a
	// `Compiler=rest` flip without a clean.
	for Key in
		["Browser", "Mountain", "Electron", "Bundle", "Compiler", "Profile"]
	{
		println!("cargo:rerun-if-env-changed={Key}");
	}

	let Named = std::env::var("Profile").unwrap_or_else(|_| {
		if Electron == "true" {
			if Compiler.eq_ignore_ascii_case("rest") {
				"debug-electron-rest".into()
			} else {
				"debug-electron".into()
			}
		} else if MountainProfile == "true" {
			"debug-mountain".into()
		} else if Browser == "true" {
			"debug".into()
		} else {
			"unknown".into()
		}
	});

	let Workbench = if Electron == "true" {
		"Electron"
	} else if MountainProfile == "true" {
		"Mountain"
	} else if Browser == "true" {
		"Browser"
	} else {
		"Unknown"
	};

	let CompilerLabel =
		if Compiler.is_empty() { "default" } else { Compiler.as_str() };

	println!("cargo:rustc-env=Profile={Named}");

	println!("cargo:rustc-env=Pack={Workbench}");

	println!("cargo:rustc-env=Bundle={Bundle}");

	println!("cargo:rustc-env=Compiler={CompilerLabel}");
}

// ===========================================================================
// PostHog + OTLP sentinel: `.env.Land.PostHog` exposes Authorize /
// Beam / Report / Brand and the OTLP / Disable / Trace overlay knobs.
// TierEnvironment.sh sources that overlay before cargo runs, so values are
// available here. Bake them as `cargo:rustc-env` so Mountain reads a single
// source of truth across every build profile without a hardcoded const.
// ===========================================================================

fn PropagatePostHogSentinel() {
	for Key in [
		"Authorize",
		"Beam",
		"Report",
		"Brand",
		"Pipe",
		"Emit",
		"Capture",
		"Trace",
	] {
		println!("cargo:rerun-if-env-changed={Key}");
	}

	let Key = std::env::var("Authorize").unwrap_or_else(|_| "".into());

	let Host = std::env::var("Beam")
		.unwrap_or_else(|_| "https://eu.i.posthog.com".into());

	let Enabled = std::env::var("Report").unwrap_or_else(|_| "true".into());

	let DistinctID = std::env::var("Brand").unwrap_or_default();

	let Pipe = std::env::var("Pipe")
		.unwrap_or_else(|_| "http://127.0.0.1:4318".into());

	let Emit = std::env::var("Emit").unwrap_or_else(|_| "true".into());

	let TelemetryCapture =
		std::env::var("Capture").unwrap_or_else(|_| "true".into());

	let TraceFilter = std::env::var("Trace").unwrap_or_else(|_| "all".into());

	println!("cargo:rustc-env=Authorize={Key}");

	println!("cargo:rustc-env=Beam={Host}");

	println!("cargo:rustc-env=Report={Enabled}");

	println!("cargo:rustc-env=Brand={DistinctID}");

	println!("cargo:rustc-env=Pipe={Pipe}");

	println!("cargo:rustc-env=Emit={Emit}");

	println!("cargo:rustc-env=Capture={TelemetryCapture}");

	println!("cargo:rustc-env=Trace={TraceFilter}");
}

// ===========================================================================
// Tier-gating: read `.env.Land` at the workspace root, expose every value as
// `cargo:rustc-env=Tier<Capability>=<Value>` so `env!("TierFileSystem")` works
// at runtime, and activate matching Cargo features so `#[cfg(feature = "...")]`
// arms compile in.
//
// The feature-name whitelist below is intentional: an unknown pair in
// `.env.Land` produces a `cargo:warning` but never activates anything,
// so typos fail loud at `cargo build` instead of silently at runtime.
//
// See `Documentation/GitHub/Workflow/TierGatedImplementationSelection.md`
// for the full build-time propagation workflow.
// ===========================================================================

fn PropagateTierGating() {
	// Emit defaults for every tier variable FIRST so that `env!("Tier...")` at
	// compile time always resolves, even when `.env.Land` is absent or when a
	// file exists but omits a key. File values emitted later override - Cargo
	// honours the last `rustc-env` for a given key.
	EmitTierDefaults();

	// Emit per-subsystem Cargo features from .env.Land tier values. A feature
	// is activated when the tier is neither Disabled nor Node (i.e. the native
	// Mountain handler is in use), so `#[cfg(feature = "Terminal")]` gates
	// native dispatch paths at compile time.
	EmitTierFeatures();

	let Manifest = std::env::var("CARGO_MANIFEST_DIR")
		.expect("CARGO_MANIFEST_DIR must be set");

	let ManifestPath = std::path::PathBuf::from(Manifest);

	// Mountain/Cargo.toml is at Land/Element/Mountain/Cargo.toml - three
	// ancestors up (Mountain → Element → Land) is the Land monorepo root,
	// four is the repo root. Try both to find the env file.
	let Ancestors:Vec<_> =
		ManifestPath.ancestors().take(5).map(|p| p.to_path_buf()).collect();

	for Base in &Ancestors {
		for Candidate in [".env.Land", ".env.Land.Sample"] {
			let Full = Base.join(Candidate);

			if !Full.exists() {
				continue;
			}

			println!("cargo:rerun-if-changed={}", Full.display());

			let Contents = match std::fs::read_to_string(&Full) {
				Ok(text) => text,

				Err(error) => {
					println!(
						"cargo:warning=Failed to read {}: {}",
						Full.display(),
						error
					);

					return;
				},
			};

			ApplyEnvironmentFile(&Full, &Contents);

			// Stop after the first env file we find - subsequent ones would
			// duplicate directives (defaults are already emitted upstream).
			return;
		}
	}
}

/// Parse a loaded `.env.Land` file body, emitting `rustc-env` overrides and
/// `rustc-cfg` feature flags for recognised tier values.
fn ApplyEnvironmentFile(Path:&std::path::Path, Contents:&str) {
	for Line in Contents.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Pair = Trimmed.split_once('=');

		let (Key, Value) = match Pair {
			Some(pair) => pair,

			None => continue,
		};

		let Key = Key.trim();

		let Value = Value.trim().trim_matches('"');

		if !Key.starts_with("Tier") {
			continue;
		}

		// Override the default emitted by EmitTierDefaults. Multiple
		// rustc-env directives for the same key: last wins.
		println!("cargo:rustc-env={}={}", Key, Value);

		let FeatureName = format!("{}{}", Key, Value);

		if IsDeclaredTierFeature(&FeatureName) {
			println!("cargo:rustc-cfg=feature=\"{}\"", FeatureName);
		} else if IsDefaultTierValue(Key, Value) {

			// Default-tier values (gRPC, Layer2, Standard, ...) do not need
			// Cargo features - they are the compiled-in baseline. Silent.
		} else {
			println!(
				"cargo:warning={}={} declared in {} but has no matching Cargo \
				 feature - update IsDeclaredTierFeature or Cargo.toml",
				Key,
				Value,
				Path.display()
			);
		}
	}
}

/// Emit compile-time defaults for every tier variable. Called unconditionally
/// so `env!(...)` in LandFixTier resolves even in a clean checkout with no
/// `.env.Land` file.
fn EmitTierDefaults() {
	for (Key, Default) in [
		("TierRemoteProcedureCall", "gRPC"),
		("TierHTTPProxy", "HandRolled"),
		("TierLogger", "Standard"),
		("TierFileSystem", "Layer2"),
		("TierFindFiles", "Layer3"),
		("TierGlob", "JavaScript"),
		("TierFileWatcher", "Stub"),
		("TierSchemeAssets", "Embedded"),
		("TierConfiguration", "Cache"),
		("TierDiagnostics", "Full"),
		("TierClipboard", "Layer3"),
		("TierOpenExternal", "Layer3"),
		("TierDocumentMirror", "Full"),
		("TierExtensionActivation", "Parallel8"),
		("TierExtensionScan", "Sequential"),
		("TierModuleCache", "Simple"),
		("TierTelemetry", "Synchronous"),
		// Per-subsystem routing tiers (see .env.Land). All default to Mountain
		// except where the Atomic-branch baseline diverges (Tasks, Auth →
		// Node; WebSocket → Disabled until Mist server lands).
		("TierIPC", "Mountain"),
		("TierTerminal", "Mountain"),
		("TierSCM", "Mountain"),
		("TierDebug", "Mountain"),
		("TierLanguageFeatures", "Mountain"),
		("TierSearch", "Mountain"),
		("TierOutputChannel", "Mountain"),
		("TierNativeHost", "Mountain"),
		("TierTreeView", "Mountain"),
		("TierStorage", "Mountain"),
		("TierModel", "Mountain"),
		("TierTasks", "Node"),
		("TierAuth", "Node"),
		("TierEncryption", "Mountain"),
		("TierExtensionHost", "Process"),
		("TierWebSocket", "Disabled"),
		// TierCommandEventBroadcast - opt-in dual-emit on `Command.Execute`
		// gRPC arm so subscribers of `vscode.commands.onDidExecuteCommand`
		// see commands invoked from extension hosts (not just workbench).
		// Off by default because every gRPC executeCommand adds an extra
		// Vine notification roundtrip; flip to `On` when an extension
		// peer needs the event.
		("TierCommandEventBroadcast", "Off"),
		// Shim tier: experimental deep-hook intercept layer.
		// None → all shim code compiled out (default: zero overhead).
		// Proxy → audit-only observation.
		// Replace → individual service shim replacement.
		// Own → Land owns InstantiationService container.
		// Preempt → Land controls BrowserMain.open().
		("TierShim", "None"),
	] {
		println!("cargo:rustc-env={}={}", Key, Default);
	}

	// Optional cfg flag for builds that omit the Cocoon Node.js host entirely.
	// Activated by setting `TierExtensionHost=WebWorker` in `.env.Land`; gates
	// out `CocoonManagement.rs` spawn logic via `#[cfg(not(no_node_host))]`.
	let TierExtensionHost =
		std::env::var("TierExtensionHost").unwrap_or_else(|_| {
			ReadTierValueFromEnvironmentFile("TierExtensionHost")
				.unwrap_or_else(|| "Process".into())
		});

	if TierExtensionHost == "WebWorker" {
		println!("cargo:rustc-cfg=no_node_host");
	}
}

/// Emit per-subsystem Cargo feature flags from .env.Land tier values. A
/// feature is activated when the tier is neither Disabled nor Node - i.e.
/// the native Mountain handler is active - so `#[cfg(feature = "...")]`
/// gates compile-time dispatch paths.
fn EmitTierFeatures() {
	let Mappings = [
		("TierTerminal", "Terminal"),
		("TierSCM", "SCM"),
		("TierDebug", "Debug"),
		("TierLanguageFeatures", "LanguageFeatures"),
		("TierSearch", "Search"),
		("TierOutputChannel", "OutputChannel"),
		("TierNativeHost", "NativeHost"),
		("TierTreeView", "TreeView"),
		("TierStorage", "Storage"),
		("TierModel", "Model"),
		("TierFileSystem", "FileSystem"),
		("TierEncryption", "Encryption"),
		("TierTasks", "Tasks"),
		("TierAuth", "Auth"),
	];

	for (EnvironmentKey, FeatureName) in &Mappings {
		emit_feature_from_tier(EnvironmentKey, FeatureName);
	}
}

/// Read a single tier env key and emit a Cargo feature if the value is an
/// active tier - i.e. neither Disabled nor Node. Uses the .env.Land file
/// first (matching PropagateTierGating semantics), falling back to the
/// process environment.
fn emit_feature_from_tier(EnvironmentKey:&str, FeatureName:&str) {
	let Value = std::env::var(EnvironmentKey).unwrap_or_else(|_| {
		ReadTierValueFromEnvironmentFile(EnvironmentKey).unwrap_or_default()
	});

	if Value != "Disabled" && Value != "Node" && !Value.is_empty() {
		println!("cargo:rustc-cfg=feature=\"{}\"", FeatureName);
	}
}

/// Whitelist of Rust-side tier feature names. An unknown combination in
/// `.env.Land` surfaces as a build warning rather than a silent no-op.
fn IsDeclaredTierFeature(Name:&str) -> bool {
	matches!(
		Name,
		"TierRemoteProcedureCallSharedMemory"
			| "TierHTTPProxyHyper"
			| "TierLoggerRing"
			| "TierFileSystemLayer4"
			| "TierFindFilesLayer4"
			| "TierGlobNative"
			| "TierFileWatcherLayer4"
			// TierSchemeAssets non-default values:
			//   FileSystem → assets served from disk via static_root fallback;
			//                LocalhostPlugin.rs gates static_root on this feature.
			//   Hybrid     → reserved for future mixed embedding strategies.
			| "TierSchemeAssetsFileSystem"
			| "TierSchemeAssetsHybrid"
			| "TierConfigurationEager"
			| "TierDiagnosticsDelta"
			| "TierClipboardLayer4"
			| "TierOpenExternalLayer4"
			| "TierExtensionScanParallel"
			// Per-subsystem silo tiers (from EmitTierFeatures):
			| "Terminal"
			| "SCM"
			| "Debug"
			| "LanguageFeatures"
			| "Search"
			| "OutputChannel"
			| "NativeHost"
			| "TreeView"
			| "Storage"
			| "Model"
			| "FileSystem"
			| "Encryption"
			| "Tasks"
			| "Auth"
	)
}

/// Whitelist of tier (Key, Value) pairs that are compiled-in defaults - they
/// don't activate a Cargo feature because they ARE the baseline. Keeping a
/// dedicated table (rather than one big negation) means typos in `.env.Land`
/// still surface as warnings; only the exact default-value spelling is
/// silent.
fn IsDefaultTierValue(Key:&str, Value:&str) -> bool {
	matches!(
		(Key, Value),
		("TierRemoteProcedureCall", "gRPC")
			| ("TierHTTPProxy", "HandRolled")
			| ("TierLogger", "Standard")
			| ("TierFileSystem", "Layer2" | "Layer3")
			| ("TierFindFiles", "Layer3")
			| ("TierGlob", "JavaScript")
			| ("TierFileWatcher", "Stub")
			// Only Embedded is the silent default; FileSystem emits a cfg feature.
			| ("TierSchemeAssets", "Embedded" | "FileSystem")
			| ("TierConfiguration", "Cache")
			| ("TierDiagnostics", "Full")
			| ("TierClipboard", "Layer3" | "Layer5")
			| ("TierOpenExternal", "Layer3")
			| ("TierDocumentMirror", "Full" | "Lazy")
			| (
				"TierExtensionActivation",

				"Sequential" | "Parallel4" | "Parallel8" | "Parallel16"
			) | ("TierExtensionScan", "Sequential")
			| ("TierModuleCache", "Off" | "Simple" | "Shared")
			| ("TierTelemetry", "Synchronous" | "Batched" | "Off")
			// TierIPC is a runtime-only TS tier (read via std::env::var at runtime,
			// not compiled into Cargo features). All values are defaults from
			// Mountain's perspective - no Cargo feature needed.
			| ("TierIPC", "Mountain" | "NodeDeferred" | "Node")
			// Per-subsystem routing tiers (mod.rs reads via env!() at runtime
			// and routes to native vs. Cocoon vs. disabled).
			| ("TierTerminal", "Mountain" | "Node")
			| ("TierSCM", "Mountain" | "Node")
			| ("TierDebug", "Mountain" | "Node")
			| ("TierLanguageFeatures", "Mountain" | "Node")
			| ("TierSearch", "Mountain" | "Node")
			| ("TierOutputChannel", "Mountain" | "Node")
			| ("TierNativeHost", "Mountain" | "Node")
			| ("TierTreeView", "Mountain" | "Node")
			| ("TierStorage", "Mountain" | "Node")
			| ("TierModel", "Mountain" | "Node")
			// `WebSocket` routes Sky→Cocoon over the Mist WS transport
			// (B7-S6); a runtime-only TS routing value - Mountain's
			// dispatch arms forward tasks:*/auth:* to Cocoon regardless,
			// so no Cargo feature is involved.
			| ("TierTasks", "Mountain" | "Node" | "WebSocket")
			| ("TierAuth", "Mountain" | "Node" | "WebSocket")
			| ("TierEncryption", "Mountain" | "Node")
			| ("TierExtensionHost", "Process" | "WebWorker" | "Disabled")
			| ("TierWebSocket", "Disabled" | "Mountain" | "Mist")
			| ("TierCommandEventBroadcast", "On" | "Off")
			| ("TierShim", "None" | "Proxy" | "Replace" | "Own" | "Preempt")
	)
}

/// Read a single tier key from the `.env.Land` file by walking up from
/// `CARGO_MANIFEST_DIR`. Used to keep the `tauri.conf.json` mutation in
/// sync with `PropagateTierGating` even when the process env is stale.
///
/// Returns `None` when the env file is absent or the key is not found.
fn ReadTierValueFromEnvironmentFile(Key:&str) -> Option<String> {
	let Manifest = std::env::var("CARGO_MANIFEST_DIR").ok()?;

	let ManifestPath = std::path::PathBuf::from(Manifest);

	for Base in ManifestPath.ancestors().take(5) {
		for Candidate in [".env.Land", ".env.Land.Sample"] {
			let Full = Base.join(Candidate);

			if !Full.exists() {
				continue;
			}

			let Contents = std::fs::read_to_string(&Full).ok()?;

			for Line in Contents.lines() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty() || Trimmed.starts_with('#') {
					continue;
				}

				match Trimmed.split_once('=') {
					Some((K, V)) => {
						if K.trim() == Key {
							return Some(
								V.trim().trim_matches('"').to_string(),
							);
						}
					},

					_ => {},
				}
			}

			// File found but key absent - stop here, don't search parents.
			return None;
		}
	}

	None
}
