//! # Build::Scripts: compile every source script into OUT_DIR
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), Box<dyn Error>>`: runs the one script tree lane
//!   (`Reactor` when `ReactorBuild` is enabled, otherwise `Walk`), then
//!   pre-binds the build-known boolean of the webview offline event script into
//!   `OfflineScript.true.js` and `OfflineScript.false.js` through
//!   `Syntactic::TypeScript::Bind::Fn`.
//! - `MUST` fail when the compiled offline script is absent, so a missing
//!   build-time output is never silently papered over.

/// Compile every TypeScript script under `Configuration/Source` into
/// `OUT_DIR/<relative>.js`.
///
/// A script is a `.ts`/`.cts` file beside the Rust module that places it
/// (e.g. `Binary/Build/WindowBuild/TauriDiag.ts` beside `WindowBuild.rs`):
/// real code, compiled by OXC to the JavaScript the crate includes through
/// `Script!`. The tree is walked, so adding a script needs no change here.
///
/// With the opt-in `ReactorBuild` feature the phase runs through the typed
/// incremental lane in `Build/Reactor.rs` (per-unit digests, content-addressed
/// `Hosted::Cache::Manager` records under the shared
/// `Hosted::Cache::Layout::Directory(Target, Kind::Mountain_Script)` root,
/// bounded parallel transpile, atomic write-if-changed); without it the
/// default `Walk` lane runs. Both
/// lanes take the one script tree from `Build::Discover`, which also emits the
/// single root-directory `cargo:rerun-if-changed` trigger.
pub(super) fn Fn() -> Result<(), Box<dyn std::error::Error>> {
	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source");

	let Target = PathBuf::from(
		Hosted::Environment::Typed::ReadOutDirectory()
			.ok_or(std::env::VarError::NotPresent)?,
	);

	#[cfg(feature = "ReactorBuild")]
	{
		super::Reactor::Fn(&Source, &Target)?;
	}

	#[cfg(not(feature = "ReactorBuild"))]
	{
		super::Walk::Fn(&Source, &Target)?;
	}

	// Pre-bind the build-known offline flag once at build time: the runtime
	// then selects an embedded string instead of parsing and re-emitting OXC
	// output on every lifecycle change.
	let Offline = Target
		.join("Environment")
		.join("Interface")
		.join("WebviewProvider")
		.join("Runtime")
		.join("OfflineScript.js");

	let Compiled = std::fs::read_to_string(&Offline)?;

	for (Suffix, Value) in [("true", true), ("false", false)] {
		let Bound = Syntactic::TypeScript::Bind::Fn(
			&Compiled,
			&serde_json::json!({ "__LAND_OFFLINE__": Value }),
		)?;

		std::fs::write(Offline.with_extension(format!("{Suffix}.js")), Bound)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};
