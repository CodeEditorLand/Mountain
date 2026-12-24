//! # Build::Scripts: compile every source script into OUT_DIR

/// Compile every TypeScript script under `Configuration/Source` into
/// `OUT_DIR/<relative>.js`.
///
/// A script is a `.ts`/`.cts` file beside the Rust module that places it
/// (e.g. `Binary/Build/WindowBuild/TauriDiag.ts` beside `WindowBuild.rs`):
/// real code, compiled by OXC to the JavaScript the crate includes through
/// `Script!`. The tree is walked, so adding a script needs no change here.
pub(super) fn Fn() -> Result<(), Box<dyn std::error::Error>> {
	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?);

	Walk::Fn(&Source, &Source, &Target)?;

	use std::path::PathBuf;

	Ok(())
}

use std::path::Path;

use super::Walk;
