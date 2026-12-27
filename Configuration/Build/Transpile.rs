//! # Build::Transpile: compile one TypeScript script to JavaScript
//!
//! ## Contract
//!
//! - `Fn(File) -> Result<String, Box<dyn Error>>`: reads one script and
//!   delegates to `Source`.
//! - `Source(Text, File) -> Result<String, Box<dyn Error>>`: delegates to the
//!   one shared single-file TypeScript transpiler `Rest::Transpile::Fn`
//!   (`Syntactic::TypeScript::Parse` boundary, OXC semantic pass with enum
//!   evaluation, TypeScript transform, codegen with annotation/legal comments
//!   preserved and module syntax kept as written). The build script depends on
//!   `Rest` (already in Mountain's build graph through `Maintain`) instead of
//!   carrying a second OXC pipeline.
//!
//! ## Limits
//!
//! - Single-file only; no module resolution or bundling. The target is OXC's
//!   `esnext` with the module kind preserved.

/// Compile one TypeScript script to JavaScript with the shared OXC pipeline.
#[cfg_attr(feature = "ReactorBuild", allow(dead_code))]
pub(super) fn Fn(File:&Path) -> Result<String, Box<dyn std::error::Error>> {
	let Text = std::fs::read_to_string(File)?;

	Source(&Text, File)
}

/// Compile one TypeScript script already read into memory with the shared OXC
/// pipeline. `File` supplies the path and extension used by the shared
/// source-type map and diagnostics.
pub(super) fn Source(
	Text:&str,

	File:&Path,
) -> Result<String, Box<dyn std::error::Error>> {
	let FilePath = File.display().to_string();

	Rest::Transpile::Fn(Text, &FilePath, None).map_err(Into::into)
}

use std::path::Path;
