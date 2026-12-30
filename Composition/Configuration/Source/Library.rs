//! # MountainComposition: Mountain's build-script composition, owned by the MountainComposition leaf
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, IsDev:bool) -> Result<(), String>`: run Mountain's ordered
//!   build pipeline from `Root`, emit generated tables into
//!   `Root/Configuration/Generated/Rest`
//!   (`Common::Surface::Path::Roots::RestGeneratedRoot::Const`), and return the
//!   outcome.
//! - `Generated() -> PathBuf`: `Configuration/Generated/Rest` under the
//!   Mountain root.
//! - `Out(<File>, <Text>)`: write one generated file through
//!   `Eliminate::Stage::Emit` (provenance + write-if-changed).
//! - `Require_Fact(<At>, <What>, <File>) -> Result<(), String>`: refuse a
//!   missing required fact file, naming it and the generated file it would
//!   derive (shared by every Rest-fact emitter).
//! - `MUST` restore the process working directory after running (mechanism:
//!   saved cwd + restore on every exit path).
//!
//! ## Limits
//!
//! - Does not call `tauri_build::build()`; the Mountain build script keeps that
//!   call (Tauri's own build hook) after this composition returns.
//! - Does not resolve the environment or write Tauri config; the child modules
//!   own those.

/// Run Mountain's ordered build pipeline from `Root`.
///
/// # Errors
///
/// Returns the failing stage's message when any emitter, directive emission or
/// manifest check fails.
pub fn Fn(Root:&Path, IsDev:bool) -> Result<(), String> {
	let Original = std::env::current_dir().map_err(|Each| Each.to_string())?;

	let Absolute = match Root.is_absolute() {
		true => Root.to_path_buf(),

		false => Original.join(Root),
	};

	std::env::set_current_dir(&Absolute).map_err(|Each| {
		format!("cannot enter {}: {Each}", Absolute.display())
	})?;

	let Outcome = Run(IsDev);

	let _ = std::env::set_current_dir(&Original);

	Outcome.map_err(|Each| Each.to_string())
}

pub mod Fact;

pub mod Model;

pub mod Registry;

pub mod Tauri;

pub mod Config;

pub mod Pipeline;

/// Whether the `DevLog` Cargo feature is active for the running build script.
pub fn DevLog_Active() -> bool {
	Hosted::Environment::Read::String("CARGO_FEATURE_DEVLOG").is_some()
}

/// The generated runtime resource-path constants from the one resource table.
pub fn Resource_Path_Constants() -> String {
	Common::Bundle::ResourceTable::Render::Runtime::Fn()
}

use std::path::Path;

use crate::Pipeline::{
	Generated::Fn as Generated,
	Out::Fn as Out,
	Prepare_Frontend::Fn as Prepare_Frontend,
	Require_Fact::Fn as Require_Fact,
	Run::Fn as Run,
	SourceGeneratedRoot::Const as SourceGeneratedRoot,
};
