//! # Build::Scripts: compile every source script into OUT_DIR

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
/// manifest under `OUT_DIR/land-build-reactor`, bounded parallel transpile,
/// atomic write-if-changed); without it the default `Walk` lane runs. Both
/// lanes take the one script tree from `Build::Discover`, which also emits the
/// directory and file `cargo:rerun-if-changed` triggers.
pub(super) fn Fn() -> Result<(), Box<dyn std::error::Error>> {
	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?);

	#[cfg(feature = "ReactorBuild")]
	{
		super::Reactor::Fn(&Source, &Target)?;
	}

	#[cfg(not(feature = "ReactorBuild"))]
	{
		super::Walk::Fn(&Source, &Target)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};
