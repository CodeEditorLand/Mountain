//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery::ResolveServeScriptStandalone: handleless resolve
//!
//! ## Contract
//!
//! - `Fn() -> Result<PathBuf, String>`: resolves `serve.js` without a Tauri
//!   `AppHandle` (route smoke gates).
//!
//! ## Limits
//!
//! - Returns the refusal text naming every tried path.

/// Resolves `serve.js` without a Tauri `AppHandle` (route smoke gates).
///
/// # Errors
///
/// Returns the refusal text naming every tried path.
pub fn Fn() -> Result<PathBuf, String> {

	let Candidates = Candidates::Fn(None);

	Candidates.iter().find(|Path| Path.exists()).cloned().ok_or_else(|| {
		format!(
			"Vanilla server entry not found. Tried: {}. Build the Rest tree \
			 (Element/Rest/Target/Microsoft/VSCode/serve.js) before running the \
			 Server route smoke gate.",
			Candidates
				.iter()
				.map(|Path| Path.display().to_string())
				.collect::<Vec<_>>()
				.join(", ")
		)
	})
}

use std::path::PathBuf;

use super::Candidates;
