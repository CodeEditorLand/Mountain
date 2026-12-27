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
//!   typed lane: per-unit content digests, a manifest under
//!   `OUT_DIR/land-build-reactor`, skip-unchanged, bounded parallel transpile,
//!   atomic write-if-changed, and removal of outputs whose source is gone.
//!   `LAND_BUILD_TRACE=1` prints one timing line to stderr. The default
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
	let Preset = std::env::var("LandPreset")
		.ok()
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	let BuildRoute = match Preset.as_str() {
		"Electron" => String::from("Sidecar"),

		_ => Preset,
	};

	println!("cargo:rustc-env=LAND_BUILD_ROUTE={BuildRoute}");

	println!("cargo:rerun-if-env-changed=LandPreset");

	// The bundled server entry path the runtime launcher probes comes from
	// the same host record (`Build::Resolution::Host::Server_Entry`), not a
	// hand-copied constant in the launcher.
	let ServerEntry = Maintain::Build::Resolution::Host::Server_Entry::Fn();

	println!("cargo:rustc-env=LAND_SERVER_ENTRY={ServerEntry}");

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
		let Value = std::env::var(Key).unwrap_or_else(|_| Default.to_string());

		println!("cargo:rustc-env={Key}={Value}");

		println!("cargo:rerun-if-env-changed={Key}");
	}

	// Every other `option_env!` key Mountain's sources read (derived from the
	// `option_env!("<Key>")` call sites): when the resolved build environment
	// sets it, bake it so the compile-time constant matches the tier the build
	// declared; when absent, leave the rustc-env unset so the consumer's own
	// `option_env!` fallback applies. The key is watched either way.
	//
	// `Profile`, `Pack`, `Bundle` and `Compiler` are deliberately NOT baked:
	// their only consumer is the diagnostic `[LandFix:Profile]` startup banner
	// in `Binary/Main/Entry/Parse/Run.rs`, which now reads the runtime
	// environment instead. Baking them fingerprinted Mountain for a log line
	// and split artifact reuse between variants that differ only in `Pack`
	// (`debug-bundled` vs `debug-bundled-all`).
	for Key in [
		"MistDNS",
		"NetworkCocoonPort",
		"NetworkMountainPort",
		"TierAuth",
		"TierCommandEventBroadcast",
		"TierDebug",
		"TierEncryption",
		"TierFileSystem",
		"TierLanguageFeatures",
		"TierModel",
		"TierNativeHost",
		"TierOutputChannel",
		"TierSCM",
		"TierSearch",
		"TierStorage",
		"TierTasks",
		"TierTerminal",
		"TierTreeView",
		"TierWebSocket",
	] {
		if let Ok(Value) = std::env::var(Key) {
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

	if std::env::var("CARGO_BUILDING_DOCS").is_err() && !IsDev {
		tauri_build::build();
	}

	Ok(())
}

use std::{
	hash::{Hash as _, Hasher as _},
	path::Path,
};
