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
//!   preserved and module syntax kept as written), then compacts the emitted
//!   JavaScript once through `Syntactic::TypeScript::Bind::Fn` with no
//!   bindings. The build script depends on `Rest` (already in Mountain's build
//!   graph through `Maintain`) instead of carrying a second OXC pipeline.
//! - Every script embedded through `Script!` is therefore stored minified: the
//!   runtime never parses, transforms, or re-emits a script. Scripts that need
//!   runtime request values are templates whose single `__LAND_BIND_PAYLOAD__`
//!   expression placeholder the caller replaces with a JSON object literal.
//!
//! ## Limits
//!
//! - Single-file only; no module resolution or bundling. The target is OXC's
//!   `esnext` with the module kind preserved.

/// Compile one TypeScript script to JavaScript with the shared OXC pipeline.
#[cfg_attr(feature = "ReactorBuild", allow(dead_code))]
pub(super) fn Fn(File: &Path) -> Result<String, Box<dyn std::error::Error>> {

	let Text = std::fs::read_to_string(File)?;

	Source(&Text, File)
}

/// Compile one TypeScript script already read into memory with the shared OXC
/// pipeline and store its compact form. `File` supplies the path and
/// extension used by the shared source-type map and diagnostics.
pub(super) fn Source(
	Text: &str,

	File: &Path,
) -> Result<String, Box<dyn std::error::Error>> {

	let FilePath = File.display().to_string();

	let Compiled = Rest::Transpile::Fn(Text, &FilePath, None)?;

	// `Bind` with an empty object is the shared parse-and-minify emit; the
	// placeholders stay as identifiers for the parser-free runtime splice.
	let Compact =
		Syntactic::TypeScript::Bind::Fn(&Compiled, &serde_json::json!({}))
			.map_err(|Why| format!("Cannot compact {FilePath}: {Why}"))?;

	Ok(Compact)
}

use std::path::Path;
