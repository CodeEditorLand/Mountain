//! # Lowering::Entry::Expand: expand one projection into ordinary Rust source.

/// Expand one projection into ordinary Rust source.
///
/// This is a library function, not a proc macro. `Lower-Specialization` prefers
/// a generated function to a macro when the call shape is fixed, and the model
/// has exactly one call shape: the whole plan. A build script calls this once
/// and writes the result into `OUT_DIR`, so the plan is parsed once per build
/// rather than once per expansion, and the output is inspectable before rustc
/// sees it.
///
/// # Errors
///
/// Returns a message when the projection fails to lower or the generated
/// tokens are not valid Rust.
pub fn Fn(JSON:&str) -> Result<String, String> {

	let Tokens = Lower(JSON)?;

	// Formatting is not cosmetic here: the generated file is the artefact a
	// reader inspects and a reviewer diffs. Parsing it first also turns a
	// generation defect into one clear build message instead of a rustc error
	// pointing into a generated file.
	let File = syn::parse_file(&Tokens.to_string()).map_err(|Error| {
		format!("the generated model is not valid Rust: {Error}")
	})?;

	Ok(prettyplease::unparse(&File))
}

use super::super::Lower::Fn as Lower;
