//! # Build: Mountain's build script
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: runs the ordered build
//!   pipeline and emits the generated tables into
//!   `Configuration/Source/Generated/`.
//! - `Generated() -> PathBuf`: returns `Configuration/Source/Generated`, the
//!   source-tree directory the generated tables are written to.
//! - `Out(<File>, <Text>) -> Result<(), Box<dyn std::error::Error>>`: writes
//!   one generated file into `Generated()` only when its bytes change.
//! - `MUST` declare every build input with `rerun-if-changed`
//!   (`Knowledge.redb`, `Cargo.toml`, `tauri.conf.json`, `tauri.conf.json5`,
//!   `Proto/Vine.proto`) so a changed input re-runs the script.
//! - `MUST` ensure `extensions.manifest.json` exists before
//!   `tauri_build::build()` validates resource paths.
//! - Refuses an undeclared tier feature:
//!   `Compositional::Environment::Emit_Tiers` receives the feature set declared
//!   in `Cargo.toml` (mechanism: `Declared_Features`).
//!
//! ## Limits
//!
//! - Does not write into Cargo's `OUT_DIR`; generated files live beside the
//!   `include!` sites.
//! - Skips `tauri_build::build()` when `CARGO_BUILDING_DOCS` is set or
//!   `tauri_build::is_dev()` holds, so resource paths are not validated then.
//!
//! Crate root: declares the `Template`, `Cfg`, `Environment`, `Model`,
//! `Registry` and `Tauri` modules and owns `Generated`, `Out` and `main`.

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

use Compositional::Build::Build;

#[macro_use]
#[path = "Source/Template.rs"]
mod Template;

#[path = "Source/Path.rs"]
mod Path;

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
	std::path::Path::new(Path::SourceGeneratedRoot).to_path_buf()
}

/// Writes one generated file into `Generated()` when its bytes differ.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
fn Out(File:&str, Text:&str) -> Result<(), Box<dyn std::error::Error>> {
	Eliminate::Emit::Fn(
		&Generated().join(File),
		Text,
		&Eliminate::Options::Struct::Default(),
	)
	.map(|_| ())
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })
}

/// Runs the ordered build pipeline.
///
/// # Errors
///
/// Returns an error when any emitter, directive emission or manifest check
/// fails.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	if std::env::var("CARGO_FEATURE_WATER_GENERATED").is_ok() {
		let Mountain = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
		let WaterDir = Core::Home::Target();
		let Common = Common::Home::Root();

		if let Err(Error) = Map::Map::Fn(&WaterDir) {
			println!("cargo:warning=Core Map: {}", Error);
		}

		if let Err(Error) = Surface::Surface::Fn(&Common, Mountain, &WaterDir) {
			println!("cargo:warning=Core Surface: {}", Error);
		}

		if let Err(Error) = Emit::Emit::Fn(Mountain, &WaterDir) {
			println!("cargo:warning=Core Emit: {}", Error);
		}

		println!("cargo:rerun-if-changed={}", WaterDir.join("Map").display());
	}

	let mut Directives = Build::New();

	let (Environment, Discovered) =
		Compositional::Environment::Resolve(&mut Directives)?;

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

	Compositional::Environment::Emit_Tiers(
		&mut Directives,
		&Environment,
		&Compositional::Environment::Declared_Features(std::path::Path::new(
			"Cargo.toml",
		)),
	);

	Compositional::Environment::Emit_Profile(&mut Directives, &Environment);

	Compositional::Environment::Emit_PostHog(&mut Directives, &Environment);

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
