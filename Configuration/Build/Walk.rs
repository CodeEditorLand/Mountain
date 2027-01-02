//! # Build::Walk: compile every TypeScript script under one directory
//!
//! ## Contract
//!
//! - `Fn(Source, Target) -> Result<(), Box<dyn Error>>`: take the one script
//!   tree from `Build::Discover` (sorted by relative path), emit
//!   the single root-directory `cargo:rerun-if-changed` trigger, and transpile
//!   each `.ts`/`.cts` into `Target/<relative>.js`.
//! - `MUST` share discovery and watch emission with the `ReactorBuild` lane
//!   (mechanism: `Build::Discover::{Fn,Watch}`); neither lane keeps its own
//!   walk or its own watch list.
//! - `MUST` watch the root directory rather than individual files: Cargo's
//!   recursive directory watch sees added and removed scripts that per-file
//!   triggers would miss (mechanism: `Discover::Watch` emits the root).

/// Compile every discovered `.ts`/`.cts` into `Target`, watching the root
/// directory.
pub(super) fn Fn(
	Source: &Path,

	Target: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
	let Tree = super::Discover::Fn(Source)?;

	super::Discover::Watch(&Tree);

	for Each in &Tree.Files {
		let Out = Target.join(&Each.Relative).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		std::fs::write(&Out, Transpile::Fn(&Each.Path)?)?;
	}

	Ok(())
}

use std::path::Path;

use super::Transpile;
