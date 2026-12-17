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
use bbtree::unsync::BBTreeMap;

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
	let mut Checks = Backplane::Cfg::Cfg::New();

	let mut Values = Backplane::Cfg::Cfg::New();

	for Line in CfgText.lines() {
		let Line = Line.trim();

		if Line.is_empty() {
			continue;
		}

		if Line.starts_with("cargo:rustc-check-cfg=") {
			let Parsed = Backplane::Cfg::Cfg::Parse_Check(Line).map_err(
				|Each| -> Box<dyn std::error::Error> { Each.into() },
			)?;

			Checks.Merge(&Parsed);

			continue;
		}

		if Line.starts_with("cargo:rustc-cfg=") {
			let Parsed = Backplane::Cfg::Cfg::Parse(Line).map_err(
				|Each| -> Box<dyn std::error::Error> { Each.into() },
			)?;

			Values.Merge(&Parsed);

			continue;
		}

		return Err(format!("unknown cfg directive `{Line}`").into());
	}

	Checks
		.Validate()
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Values
		.Validate()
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

	let (Environment, Discovered) = ResolveEnvironment(&mut Directives);

	PrewarmEnvironment(&mut Directives, &Environment, &Discovered)?;

	EmitEditorModel(&mut Directives)?;

	EmitTrackModel(&mut Directives)?;

	EmitCfgFlags(&mut Directives)?;

	EmitCommandRegistry(&mut Directives)?;

	EmitRouteRegistration(&mut Directives)?;

	EmitTerminals(&mut Directives)?;

	VerifyProtocolAuthority(&mut Directives)?;

	VerifyNotice()?;

	if !tauri_build::is_dev() {
		Directives.Watch("Cargo.toml");
		Directives.Watch("tauri.conf.json");
		Directives.Watch("tauri.conf.json5");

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
				let BinaryName = BinaryName();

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
						"../Rest/Target/Microsoft/VSCode/node_modules.asar"
							.into(),
						Value::String(
							"Static/Application/node_modules.asar".into(),
						),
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

		Directives.Set("CARGO_PKG_VERSION", &Version);
	}

	Directives.Watch("Proto/Vine.proto");

	PropagateTierGating(&mut Directives, &Environment);

	PropagateProfileSentinel(&mut Directives, &Environment);

	PropagatePostHogSentinel(&mut Directives, &Environment);

	Directives.Validate()?;

	for Line in Directives.Lines() {
		println!("{Line}");
	}

	// Ensure extensions.manifest.json exists before tauri_build::build()
	// validates resource paths. Rest derives the manifest (`Rest server`
	// writes it into its tree from the extensions it placed), and Sky no
	// longer copies it - no JavaScript copying at all. This stub covers the
	// edge case of a direct `cargo build -p Mountain` run without a prior
	// `Rest server`.
	// At runtime LoadFromCache.rs falls back to a live scan when the array
	// is empty.
	let ExtensionsManifest = std::path::Path::new(
		"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",
	);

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

fn PropagateProfileSentinel(
	Directives:&mut Build,
	Environment:&BBTreeMap<String, String>,
) {
	let Get = |Key:&str| M!(Environment.get(Key).cloned() |> Default);

	let Browser = Get("Browser");

	let MountainProfile = Get("Mountain");

	let Electron = Get("Electron");

	let Bundle = Get("Bundle");

	let Compiler = Get("Compiler");

	// rerun on any of these changing so incremental builds pick up a
	// `Compiler=rest` flip without a clean.
	for Key in
		["Browser", "Mountain", "Electron", "Bundle", "Compiler", "Profile"]
	{
		Directives.Watch_Env(Key);
	}

	let Named = match Environment.get("Profile") {
		Some(Value) => Value.clone(),

		None => {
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
		},
	};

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

	Directives.Set("Profile", &Named);
	Directives.Set("Pack", Workbench);
	Directives.Set("Bundle", &Bundle);
	Directives.Set("Compiler", CompilerLabel);
}

// ===========================================================================
// PostHog + OTLP sentinel: `.env.Land.PostHog` exposes Authorize /
// Beam / Report / Brand and the OTLP / Disable / Trace overlay knobs.
// TierEnvironment.sh sources that overlay before cargo runs, so values are
// available here. Bake them as `cargo:rustc-env` so Mountain reads a single
// source of truth across every build profile without a hardcoded const.
// ===========================================================================

fn PropagatePostHogSentinel(
	Directives:&mut Build,
	Environment:&BBTreeMap<String, String>,
) {
	let Get = |Key:&str, Default:&str| {
		Environment.get(Key).cloned().unwrap_or_else(|| Default.to_string())
	};

	let Key = Get("Authorize", "");

	let Host = Get("Beam", "https://eu.i.posthog.com");

	let Enabled = Get("Report", "true");

	let DistinctID = Get("Brand", "");

	let Pipe = Get("Pipe", "http://127.0.0.1:4318");

	let Emit = Get("Emit", "true");

	let TelemetryCapture = Get("Capture", "true");

	let TraceFilter = Get("Trace", "all");

	Directives.Set("Authorize", &Key);
	Directives.Set("Beam", &Host);
	Directives.Set("Report", &Enabled);
	Directives.Set("Brand", &DistinctID);
	Directives.Set("Pipe", &Pipe);
	Directives.Set("Emit", &Emit);
	Directives.Set("Capture", &TelemetryCapture);
	Directives.Set("Trace", &TraceFilter);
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

fn PropagateTierGating(
	Directives:&mut Build,
	Environment:&BBTreeMap<String, String>,
) {
	// Emit compile-time defaults for every discovered Tier* key FIRST so
	// `env!("Tier...")` always resolves, even when a key is absent from the
	// active files. Values from the resolved environment are emitted after and
	// override (Cargo honours the last `rustc-env` for a key).
	EmitTierDefaults(Directives);

	EmitTierFeatures(Directives, Environment);

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") {
			continue;
		}

		Directives.Set(Key, Value);
		Directives.Watch_Env(Key);
	}

	let TierExtensionHost = Environment
		.get("TierExtensionHost")
		.cloned()
		.unwrap_or_else(|| String::from("Process"));

	if TierExtensionHost == "WebWorker" {
		Directives.Flag("no_node_host");
	}
}

/// Discover the Land root: the first ancestor of `CARGO_MANIFEST_DIR` that
/// holds `.env.Land` or `.env.Land.Sample`.
fn LandRoot() -> Option<std::path::PathBuf> {
	let Manifest = std::env::var("CARGO_MANIFEST_DIR").ok()?;

	for Base in std::path::PathBuf::from(Manifest).ancestors().take(5) {
		if Base.join(".env.Land").is_file()
			|| Base.join(".env.Land.Sample").is_file()
		{
			return Some(Base.to_path_buf());
		}
	}

	None
}

/// Whether this run is a production build - the same predicate
/// `Codegen::Product::Production` uses, so both readers agree on which files
/// load.
fn IsProduction() -> bool {
	let Node = M!(std::env::var("NODE_ENV") |> Default);

	let Profile = M!(std::env::var("Profile") |> Default);

	Node == "production"
		|| Profile.contains("release")
		|| Profile.contains("Release")
}

/// Read one `.env.Land*` file into the map. Keys and values are discovered
/// from the file, never listed here.
fn ReadEnvFile(
	At:&std::path::Path,

	Out:&mut BBTreeMap<String, String>,

	Discovered:&mut BTreeSet<String>,
) {
	let Ok(Contents) = std::fs::read_to_string(At) else {
		return;
	};

	for Line in Contents.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Trimmed = Trimmed.strip_prefix("export ").unwrap_or(Trimmed);

		let Some((Key, Value)) = Trimmed.split_once('=') else {
			continue;
		};

		let Key = Key.trim();

		if Key.is_empty()
			|| !Key.chars().all(|Each| Each.is_alphanumeric() || Each == '_')
		{
			continue;
		}

		Out.insert(Key.to_string(), Unquote(Value));

		Discovered.insert(Key.to_string());
	}
}

/// Strip the shell quoting an `.env.Land*` value may carry.
fn Unquote(Value:&str) -> String {
	let Value = Value.trim();

	for Quote in ['"', '\''] {
		if Value.len() >= 2
			&& Value.starts_with(Quote)
			&& Value.ends_with(Quote)
		{
			return Value[1..Value.len() - 1].to_string();
		}
	}

	match Value.find(" #") {
		Some(Index) => Value[..Index].trim_end().to_string(),

		None => Value.to_string(),
	}
}

/// Discover and merge every `.env.Land*` input the same way
/// `Codegen::Product::Environment` does: root file, production root when
/// production, each domain overlay and its production sibling, then the
/// caller's own environment last.
///
/// Keys are discovered from the files and the caller - adding a `Tier*`,
/// `Product*` or sentinel key to an overlay is enough for this script to
/// propagate it.
fn ResolveEnvironment(
	Directives:&mut Build,
) -> (BBTreeMap<String, String>, BTreeSet<String>) {
	let mut Resolved:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Discovered:BTreeSet<String> = BTreeSet::new();

	let Some(Root) = LandRoot() else {
		for (Key, Value) in std::env::vars() {
			Resolved.insert(Key, Value);
		}

		return (Resolved, Discovered);
	};

	for Name in [".env.Land", ".env.Land.Sample"] {
		let At = Root.join(Name);

		if At.is_file() {
			ReadEnvFile(&At, &mut Resolved, &mut Discovered);

			Directives.Watch(&At.display().to_string());

			break;
		}
	}

	let Release = IsProduction();

	if Release {
		let At = Root.join(".env.Land.Production");

		if At.is_file() {
			ReadEnvFile(&At, &mut Resolved, &mut Discovered);

			Directives.Watch(&At.display().to_string());
		}
	}

	for Domain in [
		".Node",
		".Extensions",
		".PostHog",
		".Diagnostics",
		".Bundled",
		".Shim",
	] {
		let Base = format!(".env.Land{}", Domain);

		for Name in [Base.clone(), format!("{}.Sample", Base)] {
			let At = Root.join(&Name);

			if At.is_file() {
				ReadEnvFile(&At, &mut Resolved, &mut Discovered);

				Directives.Watch(&At.display().to_string());

				break;
			}
		}

		if Release {
			let At = Root.join(format!(".env.Land.Production{}", Domain));

			if At.is_file() {
				ReadEnvFile(&At, &mut Resolved, &mut Discovered);

				Directives.Watch(&At.display().to_string());
			}
		}
	}

	// Every other `.env.Land*` file is an optional overlay (RustOnly,
	// NodeFirst, Full, Production*, ...). Its keys join the discovered set so
	// they are pre-warmed, and editing it invalidates the build script.
	if let Ok(Entries) = std::fs::read_dir(&Root) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name().to_string_lossy().to_string();

			if !Name.starts_with(".env.Land") {
				continue;
			}

			let At = Entry.path();

			Directives.Watch(&At.display().to_string());
		}
	}

	// Caller environment wins, matching the product merge's last layer.
	for (Key, Value) in std::env::vars() {
		Resolved.insert(Key, Value);
	}

	(Resolved, Discovered)
}

/// Pre-warm every discovered key/value into the binary and into a generated
/// Rust module. Compile-time `env!`/`option_env!` resolve for any key declared
/// in any `.env.Land*` file; runtime code can look up the whole set through
/// the generated `Environment::Get`/`Environment::Resolve` without a hardcoded
/// key list.
fn PrewarmEnvironment(
	Directives:&mut Build,
	Environment:&BBTreeMap<String, String>,

	Discovered:&BTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	let mut Rows:Vec<(String, String)> = Vec::new();

	for Key in Discovered {
		if let Some(Value) = Environment.get(Key) {
			Directives.Set(Key, Value);
			Directives.Watch_Env(Key);

			Rows.push((Key.clone(), Value.clone()));
		}
	}

	for (Key, Value) in Environment {
		let Named = Key.starts_with("Tier")
			|| Key.starts_with("Product")
			|| Key.starts_with("Network");

		if Named && !Discovered.contains(Key) {
			Directives.Set(Key, Value);
			Directives.Watch_Env(Key);

			Rows.push((Key.clone(), Value.clone()));
		}
	}

	Rows.sort();

	let mut Text = String::from(
		"// Generated by Mountain/Build.rs from the resolved .env.Land* \
		 environment.\n// Do not edit.\npub const ALL: &[(&str, &str)] = &[\n",
	);

	for (Key, Value) in &Rows {
		Text.push_str(&format!("	({:?}, {:?}),\n", Key, Value));
	}

	Text.push_str(
		"];\n\npub fn Get(Key:&str) -> Option<&'static str> \
		 {\nALL.iter()\n.find(|(Each, _)| *Each == Key)\n.map(|(_, Value)| \
		 *Value)\n}\n\npub fn Resolve(Key:&str) -> Option<String> \
		 {\nstd::env::var(Key)\n.ok()\n.or_else(|| Get(Key).map(|Each| \
		 Each.to_string()))\n}\n\npub fn Tiers() -> impl Iterator<Item = \
		 (&'static str, &'static str)> \
		 {\nALL.iter()\n.copied()\n.filter(|(Key, _)| \
		 Key.starts_with(\"Tier\"))\n}\n",
	);

	Store::Emit::Out("Environment.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

/// Emit compile-time defaults for every `Tier*` key declared in any
/// `.env.Land*` file at the Land root. The keys are discovered from the
/// files, so a new tier is carried without editing a list here.
fn EmitTierDefaults(Directives:&mut Build) {
	let mut Defaults:BBTreeMap<String, String> = BBTreeMap::new();

	if let Some(Root) = LandRoot() {
		let mut Files:Vec<(String, std::path::PathBuf)> =
			std::fs::read_dir(&Root)
				.into_iter()
				.flatten()
				.flatten()
				.filter_map(|Entry| {
					let Name = Entry.file_name().to_string_lossy().to_string();

					Name.starts_with(".env.Land").then(|| (Name, Entry.path()))
				})
				.collect();

		Files.sort_by(|A, B| A.0.cmp(&B.0));

		for (_, At) in Files {
			let Ok(Contents) = std::fs::read_to_string(&At) else {
				continue;
			};

			for Line in Contents.lines() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty() || Trimmed.starts_with('#') {
					continue;
				}

				let Trimmed =
					Trimmed.strip_prefix("export ").unwrap_or(Trimmed);

				let Some((Key, Value)) = Trimmed.split_once('=') else {
					continue;
				};

				let Key = Key.trim();

				if Key.starts_with("Tier") && !Defaults.contains_key(Key) {
					Defaults.insert(Key.to_string(), Unquote(Value));
				}
			}
		}
	}

	for (Key, Value) in Defaults {
		Directives.Set(&Key, &Value);
	}
}

/// Emit Cargo feature cfgs from the resolved `Tier*` values. Every key and
/// every feature name is discovered - the key from the resolved environment,
/// the feature from this crate's own `Cargo.toml` - so a new tier value needs
/// no edit here.
///
/// A tier is active when its value is not one of the inactive words
/// (`Disabled`, `Node`, `None`, `Off`, `false`). The subsystem feature is the
/// key without its `Tier` prefix (`TierTerminal` → `Terminal`), and a
/// non-baseline value may name a whole-key feature
/// (`TierSchemeAssetsFileSystem`).
fn EmitTierFeatures(
	Directives:&mut Build,
	Environment:&BBTreeMap<String, String>,
) {
	let Declared = DeclaredFeatures();

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") || Value.is_empty() {
			continue;
		}

		let Base = Key.strip_prefix("Tier").unwrap_or(Key);

		let Exact = format!("{Key}{Value}");

		let Known = Declared.contains(Base) || Declared.contains(&Exact);

		if !Known {
			continue;
		}

		if matches!(
			Value.as_str(),
			"Disabled" | "Node" | "None" | "Off" | "false"
		) {
			continue;
		}

		// The subsystem feature is the key's base name only for routing
		// tiers (a value naming an implementation). A mode value such as
		// `TierTelemetry=Synchronous` is not a feature switch even when a
		// feature with that base name exists.
		let Routed = matches!(
			Value.as_str(),
			"Mountain" | "Node" | "Disabled" | "Process" | "WebWorker"
		);

		if Routed && Declared.contains(Base) {
			Directives.Value("feature", Base);
		}

		if Declared.contains(&Exact) {
			Directives.Value("feature", &Exact);
		}
	}
}

/// The feature names this crate declares in its own `Cargo.toml`.
fn DeclaredFeatures() -> BTreeSet<String> {
	let Ok(Text) = read_to_string("Cargo.toml") else {
		return BTreeSet::new();
	};

	let Ok(Value) = toml::from_str::<toml::Value>(&Text) else {
		return BTreeSet::new();
	};

	M!(Value
		.get("features")
		.and_then(|Each| Each.as_table())
		.map(|Table| Table.keys().cloned().collect())
		|> Default)
}

/// The binary name this crate builds, read from its own `Cargo.toml`
/// (`[[bin]] name`, falling back to `[package] name`).
fn BinaryName() -> String {
	let Ok(Text) = read_to_string("Cargo.toml") else {
		return String::from("Mountain");
	};

	let Ok(Value) = toml::from_str::<toml::Value>(&Text) else {
		return String::from("Mountain");
	};

	Value
		.get("bin")
		.and_then(|Each| Each.as_array())
		.and_then(|List| List.first())
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
		.or_else(|| {
			Value
				.get("package")
				.and_then(|Each| Each.get("name"))
				.and_then(|Each| Each.as_str())
				.map(|Each| Each.to_string())
		})
		.unwrap_or_else(|| String::from("Mountain"))
}
