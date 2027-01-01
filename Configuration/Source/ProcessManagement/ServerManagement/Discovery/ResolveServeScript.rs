//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery::ResolveServeScript: resolve entry script
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<PathBuf, Error_Common::Enum>`: resolves
//!   the vanilla server entry script (`serve.js`); returns the first existing
//!   candidate.
//!
//! ## Limits
//!
//! - Returns `FileSystemNotFound` when none of the candidate paths exist.

/// Resolves the vanilla server entry script (`serve.js`).
///
/// # Errors
///
/// Returns `FileSystemNotFound` when none of the candidate paths exist.
pub(crate) fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<PathBuf, Error_Common::ErrorCommon> {

	let Candidates = Candidates::Fn(Some(ApplicationHandle));

	let ScriptPath =
		Candidates.iter().find(|Path| Path.exists()).cloned().ok_or_else(
			|| {
				Error_Common::ErrorCommon::FileSystemNotFound(
					format!(
						"Vanilla server entry not found. Tried: {}. Build the Rest tree \
					 (Element/Rest/Target/Microsoft/VSCode/serve.js) before launching \
					 the Server route.",
						Candidates
							.iter()
							.map(|Path| Path.display().to_string())
							.collect::<Vec<_>>()
							.join(", ")
					)
					.into(),
				)
			},
		)?;

	dev_log!(
		"lifecycle",

		"[ServerManagement] Found vanilla server entry at: {}",

		ScriptPath.display()
	);

	Ok(ScriptPath)
}

use std::path::PathBuf;

use Common::Error::Common as Error_Common;

use tauri::AppHandle;

use super::Candidates;

use crate::dev_log;
