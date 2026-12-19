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
//! The emitters live in focused modules beside this file: `Build/Model.rs`
//! (editor model, track model, protocol authority, notice), `Build/Registry.rs`
//! (commands, routes, terminals), `Build/Cfg.rs` (cfg flags),
//! `Build/Environment.rs` (env prewarm) and `Build/Tauri.rs` (Tauri config and
//! extension manifest). This file is the ordered pipeline that calls them.
//!
//! The generated tables are written to `Configuration/Source/Generated/` (the
//! source tree, beside the `include!` sites), not to Cargo's `OUT_DIR`.
//!
//! ## What it refuses
//!
//! - A stale rebuild: every input is declared with `rerun-if-changed` -
//!   `Knowledge.redb`, `Cargo.toml`, `tauri.conf.json`, `tauri.conf.json5` and
//!   `Proto/Vine.proto` - so a change to any of them re-runs the script instead
//!   of leaving old generated output in place.
//! - A missing manifest at build time: the extension manifest is ensured to
//!   exist before `tauri_build::build()` is reached.
//! - An undeclared tier feature: emission is gated on the features this crate
//!   declares in `Cargo.toml` (`Connective::Environment::Emit_Tier_Features`),
//!   so a feature name outside the declared set is not written into the
//!   environment.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Connective::Build::Build;

#[macro_use]
#[path = "Source/Template.rs"]
mod Template;

#[path = "Build/Cfg.rs"]
mod Cfg;

#[path = "Build/Environment.rs"]
mod Environment;

#[path = "Build/Model.rs"]
mod Model;

#[path = "Build/Registry.rs"]
mod Registry;

#[path = "Build/Tauri.rs"]
mod Tauri;

use Cfg::EmitCfgFlags;
use Environment::PrewarmEnvironment;
use Model::{
	EmitEditorModel,
	EmitTrackModel,
	VerifyClaims,
	VerifyProtocolAuthority,
};
use Registry::{
	EmitRouteRegistration,
	SettleExpandedRegistries,
	SettleRegistries,
};
use Tauri::{Configure_Tauri, Ensure_Extensions_Manifest};

/// The source-tree directory the generated tables are written to
/// (`Configuration/Source/Generated`): the files are committed beside the
/// sources that `include!` them, not hidden in Cargo's `OUT_DIR`.
pub(crate) fn Generated() -> std::path::PathBuf {
	std::path::Path::new("Configuration/Source/Generated").to_path_buf()
}

fn Out(File:&str, Text:&str) -> Result<(), Box<dyn std::error::Error>> {
	Store::Emit::Out_At(&Generated(), File, Text)
		.map(|_| ())
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	if std::env::var("CARGO_FEATURE_WATER_GENERATED").is_ok() {
		let Mountain = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
		let WaterDir = Mountain.join("../Water/Target");
		let Common = Mountain.join("../Common");

		if let Err(Error) = WaterCore::Map::Fn(Mountain, &WaterDir) {
			println!("cargo:warning=WaterCore Map: {}", Error);
		}

		if let Err(Error) = WaterCore::Surface::Fn(&Common, Mountain, &WaterDir) {
			println!("cargo:warning=WaterCore Surface: {}", Error);
		}

		if let Err(Error) = WaterCore::Emit::Fn(Mountain, &WaterDir) {
			println!("cargo:warning=WaterCore Emit: {}", Error);
		}

		println!("cargo:rerun-if-changed={}", WaterDir.join("maps").display());
	}

	let mut Directives = Build::New();

	let (Environment, Discovered) =
		Connective::Environment::Resolve(&mut Directives)?;

	PrewarmEnvironment(&mut Directives, &Environment, &Discovered)?;

	EmitEditorModel(&mut Directives)?;

	EmitTrackModel(&mut Directives)?;

	EmitCfgFlags(&mut Directives)?;

	SettleExpandedRegistries(&mut Directives)?;

	EmitRouteRegistration(&mut Directives)?;

	SettleRegistries(&mut Directives)?;

	VerifyProtocolAuthority(&mut Directives)?;

	VerifyClaims()?;

	Configure_Tauri(&mut Directives, &Environment)?;

	Directives.Watch("Proto/Vine.proto");

	Connective::Environment::Emit_Tiers(
		&mut Directives,
		&Environment,
		&Connective::Environment::Declared_Features(std::path::Path::new(
			"Cargo.toml",
		)),
	);

	Connective::Environment::Emit_Profile(&mut Directives, &Environment);

	Connective::Environment::Emit_PostHog(&mut Directives, &Environment);

	Directives.Emit()?;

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
