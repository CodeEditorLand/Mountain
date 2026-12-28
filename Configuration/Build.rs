//! # Build: Mountain's build script
//!
//! ## Contract
//!
//! - `main()`: run the Maintain-owned Mountain build composition
//!   (`Maintain::Build::Transaction::Mountain::Fn`) and then
//!   `tauri_build::build()` unless this is a doc build or a Tauri dev run.
//! - `Build/Scripts.rs` (`Scripts::Fn() -> Result<(), Box<dyn Error>>`):
//!   compiles every `.ts`/`.cts` under `Configuration/Source` with the OXC
//!   pipeline into `OUT_DIR/<relative>.js`, watching each source, so the crate
//!   can `include_str!` the emitted JavaScript through `Script!`. The extension
//!   map and parse are the shared `Syntactic::TypeScript::SourceType::Fn::Fn` /
//!   `Syntactic::TypeScript::Parse::Fn::Fn` boundary (`.cts` stays TypeScript
//!   CommonJS so a fragment keeps top-level `return`).
//! - `Build/Discover.rs` (`Discover::Fn(<Root>)` / `Discover::Watch(&Tree)`):
//!   the one walk of the `Configuration/Source` script tree. Both transpile
//!   lanes read it, and it emits `cargo:rerun-if-changed` for every walked
//!   directory as well as every `.ts`/`.cts` file, so a newly added or removed
//!   script reruns this build script instead of leaving a stale or missing
//!   `OUT_DIR` module.
//! - `Build/Walk.rs` (`Walk::Fn(<Source>, <Target>)`): the default lane; takes
//!   the shared discovery and compiles each `.ts`/`.cts` through
//!   `Build/Transpile.rs` (`Transpile::Fn(<File>)`), writing the JavaScript
//!   under `OUT_DIR`.
//! - `ReactorBuild` (opt-in, off by default): `Build/Reactor.rs`
//!   (`Reactor::Fn(<Source>, <Target>)`) replaces the walk with an incremental
//!   typed lane: per-unit content digests, `Hosted::Cache::Manager` records
//!   under `OUT_DIR/land-build-reactor`, skip-unchanged, bounded parallel
//!   transpile, atomic write-if-changed, and removal of outputs whose source is
//!   gone. `LAND_BUILD_TRACE=1` prints one timing line to stderr. The default
//!   feature-off path is still `Walk::Fn`.
//! - Watches the Source module-tree directories and Water tables read by
//!   `Grammar::ModuleTree!` (`Configuration/Source/VSCodeAPI`,
//!   `Configuration/Source/ExtHostRPC`, `Configuration/Source/VSCode`,
//!   `Configuration/Generated/Water/Surfaces.rs`), because a proc macro's
//!   directory reads are invisible to Cargo.
//! - `MUST` keep only the Tauri build hook here; generation and Tauri config
//!   composition live in `Maintain::Build::Transaction::Mountain` (mechanism:
//!   one call).
//! - `MUST` emit `cargo:rerun-if-changed=tauri.conf.json` and a
//!   `cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH=<hash>` of the rewritten
//!   config: `Configure_Tauri` rewrites `tauri.conf.json` during this build
//!   script, and `tauri::generate_context!` reads it at compile time without
//!   Cargo tracking that read. The hash changes whenever the effective config
//!   changes, forcing Cargo to recompile Mountain instead of copying a binary
//!   that embedded the previous `tauri.conf.json` (R24 ordering).
//! - `MUST` emit `cargo:rustc-env=<Key>=<value>` and
//!   `cargo:rerun-if-env-changed=<Key>` for the compile-time constants the
//!   runtime reads through `option_env!`: `TierShim` (default `None`), `Trace`
//!   (default empty), `Emit` (default `false`), `Pipe` (default
//!   `http://127.0.0.1:4318`) and `Capture` (default `false`). The value is
//!   the resolved build environment when present, otherwise the same default
//!   the `option_env!` consumer falls back to.
//! - `MUST` also bake every other `option_env!` key Mountain's sources read
//!   (`Bundle`, `Compiler`, `MistDNS`, `NetworkCocoonPort`,
//!   `NetworkMountainPort`, `Pack`, `Profile`, `TierAuth`,
//!   `TierCommandEventBroadcast`, `TierDebug`, `TierEncryption`,
//!   `TierFileSystem`, `TierLanguageFeatures`, `TierModel`, `TierNativeHost`,
//!   `TierOutputChannel`, `TierSCM`, `TierSearch`, `TierStorage`, `TierTasks`,
//!   `TierTerminal`, `TierTreeView`, `TierWebSocket`) when the resolved build
//!   environment sets it, and watch it with `cargo:rerun-if-env-changed`; an
//!   absent key stays unset so the consumer's `option_env!` fallback applies.
//! - `MUST` emit `cargo:rustc-env=LAND_BUILD_ROUTE=<preset>` from the build's
//!   `LandPreset` env (default `Sidecar`; the legacy `Electron` preset maps to
//!   `Sidecar` so the Tauri app keeps its window) so the packaged app opens the
//!   route it was built for when no `LandRoute`/`LandProfile` env overrides it.
//! - `MUST` skip `tauri_build::build()` when `CARGO_BUILDING_DOCS` is set or
//!   `tauri_build::is_dev()` holds, so resource paths are not validated then.
//!
//! ## Limits
//!
//! - Does not emit generated files or Tauri config itself; `Maintain` owns the
//!   composition (mechanism: `Maintain::Build::Transaction::Mountain::Fn`).
//! - The config hash uses `std::collections::hash_map::DefaultHasher` (fixed
//!   keys, deterministic within one toolchain) as a change detector, not a
//!   cryptographic digest.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]

#[path = "Build/Discover.rs"]
mod Discover;

#[path = "Build/Scripts.rs"]
mod Scripts;

#[cfg(feature = "ReactorBuild")]
#[path = "Build/Reactor.rs"]
mod Reactor;

#[path = "Build/Transpile.rs"]
mod Transpile;

#[cfg(not(feature = "ReactorBuild"))]
#[path = "Build/Walk.rs"]
mod Walk;

/// Run the Maintain-owned Mountain composition, then Tauri's build hook.
fn main() -> Result<(), Box<dyn std::error::Error>> {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let IsDev = tauri_build::is_dev();

	// The route the build was configured for is baked into the binary so the
	// packaged app launches that route when no runtime env overrides it. The
	// build driver passes the preset name (`Server`, `Sidecar`, ...); a plain
	// `cargo build` keeps the default route. The legacy `Electron` preset
	// (`Shell=Electron`, `Workbench=Desktop`) expects an external Electron
	// host and skips Mountain's own window; the Tauri app that carries the
	// desktop workbench page runs the `Sidecar` route instead.
	let Preset = Hosted::Environment::Read::String("LandPreset")
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	let BuildRoute = match Preset.as_str() {
		"Electron" => String::from("Sidecar"),

		_ => Preset,
	};

	println!("cargo:rustc-env=LAND_BUILD_ROUTE={BuildRoute}");

	println!("cargo:rerun-if-env-changed=LandPreset");

	// The compile-time constants the runtime reads through `option_env!`:
	// bake the resolved build environment (`.env.Land*`, profile env, CLI
	// overrides) into the crate so a build behaves as the tier it declared
	// instead of silently falling back to the option_env default. Each key is
	// watched so a changed resolved value reruns this script.
	for (Key, Default) in [
		("TierShim", "None"),

		("Trace", ""),

		("Emit", "false"),

		("Pipe", "http://127.0.0.1:4318"),

		("Capture", "false"),
	] {
		let Value = Hosted::Environment::Read::String(Key)
			.unwrap_or_else(|| Default.to_string());

		println!("cargo:rustc-env={Key}={Value}");

		println!("cargo:rerun-if-env-changed={Key}");
	}

	// Build-profile keys the runtime resolves through the generated
	// `Environment` table (`LandFixTier::Resolve`) rather than through an
	// `option_env!` occurrence. They are not found by the `option_env!` scan
	// below, so watch them explicitly: a changed resolved value must rerun
	// this script and regenerate `Configuration/Generated/Rest/Environment.rs`
	// with the new profile/overlay value. Without this watch a plain
	// `TierCommandEventBroadcast=On cargo build` (no feature change) would
	// reuse a cached script output and keep the previous baked value.
	const RESOLVED_PROFILE_KEYS:&[&str] = &[
		"ProductFlavor",

		"TierIPC",

		"TierWebSocket",

		"TierCommandEventBroadcast",

		"MistDNS",
	];

	for Key in RESOLVED_PROFILE_KEYS {
		println!("cargo:rerun-if-env-changed={Key}");
	}

	// Every other `option_env!` key Mountain's sources read is discovered by
	// scanning the call sites under `Configuration/Source`, so a new
	// compile-time constant is baked the moment a source reads it: when the
	// resolved build environment sets the key, bake it so the constant matches
	// the tier the build declared; when absent, leave the rustc-env unset so
	// the consumer's own `option_env!` fallback applies. The key is watched
	// either way.
	//
	// The five constants above own their defaults and are skipped here.
	//
	// `Profile`, `Pack`, `Bundle` and `Compiler` are deliberately NOT baked:
	// their only consumer is the diagnostic `[LandFix:Profile]` startup banner
	// in `Binary/Main/Entry/Parse/Run.rs`, which now reads the runtime
	// environment instead. Baking them fingerprinted Mountain for a log line
	// and split artifact reuse between variants that differ only in `Pack`
	// (`debug-bundled` vs `debug-bundled-all`).
	const OWNED:&[&str] = &["TierShim", "Trace", "Emit", "Pipe", "Capture"];

	const DIAGNOSTIC:&[&str] = &["Bundle", "Compiler", "Pack", "Profile"];

	for Key in Option_Env_Keys(&Root.join("Configuration/Source")) {
		if OWNED.contains(&Key.as_str()) || DIAGNOSTIC.contains(&Key.as_str()) {
			continue;
		}

		if let Some(Value) = Hosted::Environment::Read::String(&Key) {
			println!("cargo:rustc-env={Key}={Value}");
		}

		println!("cargo:rerun-if-env-changed={Key}");
	}

	Scripts::Fn()?;

	// `Grammar::ModuleTree!` derives the VSCodeAPI, ExtHostRPC and VSCode
	// module trees from these directories and tables at compile time. Cargo
	// does not track a proc macro's directory reads, so watch the trees and
	// data tables for added or removed files.
	for Each in [
		"Configuration/Source/VSCodeAPI",

		"Configuration/Source/ExtHostRPC",

		"Configuration/Source/VSCode",

		"Configuration/Generated/Water/Surfaces.rs",
	] {
		println!("cargo:rerun-if-changed={}", Root.join(Each).display());
	}

	Maintain::Build::Transaction::Mountain::Fn(Root, IsDev)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// The runtime resource-path constants come from the one typed resource
	// table (`Rest::Bundle::ResourceTable`): the host placements, the derived
	// Cocoon entry and the fixed frontend roots, rendered as Rust constants in
	// OUT_DIR and included by `Source/ResourcePath.rs`. A new host entry or
	// frontend root therefore reaches the runtime without a hand-copied path.
	let Resource_Constants = Rest::Bundle::ResourceTable::Render::Runtime::Fn();

	std::fs::write(
		std::path::PathBuf::from(
			Hosted::Environment::Typed::ReadOutDirectory()
				.ok_or(std::env::VarError::NotPresent)?,
		)
			.join("ResourcePath.rs"),

		Resource_Constants,
	)?;

	println!(
		"cargo:rerun-if-changed={}",

		Root.join("../Rest/Configuration/Source/Bundle/ResourceTable")
			.display()
	);

	// `Configure_Tauri` rewrote `tauri.conf.json` above; make Cargo watch it
	// and recompile Mountain whenever its content changes (proc-macro reads
	// are invisible to Cargo otherwise).
	let Tauri_Config = Root.join("tauri.conf.json");

	if let Ok(Bytes) = std::fs::read(&Tauri_Config) {
		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		Bytes.hash(&mut Hasher);

		println!(
			"cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH={:016x}",

			Hasher.finish()
		);
	}

	println!("cargo:rerun-if-changed={}", Tauri_Config.display());

	if Hosted::Environment::Read::String("CARGO_BUILDING_DOCS").is_none() && !IsDev {
		tauri_build::build();
	}

	Ok(())
}

use std::{
	hash::{Hash as _, Hasher as _},
	path::Path,
};

/// Every `option_env!("<Key>")` key read by a Rust source under `At`, sorted
/// and deduplicated. A plain scan keeps the build script free of a regex
/// dependency; a `option_env!` mentioned in a doc comment is harmless because
/// a key is only baked when the build environment actually sets it.
fn Option_Env_Keys(At:&Path) -> Vec<String> {

	let mut Out = std::collections::BTreeSet::new();

	let mut Pending = vec![At.to_path_buf()];

	while let Some(Dir) = Pending.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Pending.push(Path);

				continue;
			}

			if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&Path) else {
				continue;
			};

			let Bytes = Text.as_bytes();

			let Needle = b"option_env!";

			let mut From = 0;

			while let Some(At) = Find(&Bytes[From..], Needle) {
				let mut Index = From + At + Needle.len();

				while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace()

				{
					Index += 1;
				}

				if Index < Bytes.len() && Bytes[Index] == b'(' {
					Index += 1;
				}

				while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace()

				{
					Index += 1;
				}

				if Index < Bytes.len() && Bytes[Index] == b'"' {
					let Start = Index + 1;

					let mut End = Start;

					while End < Bytes.len() && Bytes[End] != b'"' {
						End += 1;
					}

					if End > Start {
						if let Ok(Key) = std::str::from_utf8(&Bytes[Start..End])

						{
							Out.insert(Key.to_string());
						}
					}

					From = End;
				} else {
					From = Index;
				}
			}
		}
	}

	Out.into_iter().collect()
}

/// First occurrence of `Needle` in `Haystack`.
fn Find(Haystack:&[u8], Needle:&[u8]) -> Option<usize> {

	Haystack.windows(Needle.len()).position(|Each| Each == Needle)
}
