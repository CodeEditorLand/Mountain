//! # LibraryMountain::Binary::Host::Extension::ExtensionPopulate: initial extension population
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <AppState>) -> Result<(), String>`: delegates to
//!   `ExtensionScanner::ScanAndPopulateExtensions::Fn` with the app's extension
//!   state, logging success or failure.
//! - Refuses scan/populate failure by returning `Err("Failed to scan and
//!   populate extensions: ...")` (mechanism: `Result` `match`).
//!
//! ## Limits
//!
//! - The underlying `ScanAndPopulateExtensions::Fn` currently logs and counts
//!   per-path failures and always returns `Ok(())`, so the error branch is
//!   defensive.
//! - Does not scan paths or parse manifests itself.

/// Scans and populates extensions from the configured scan paths.
///
/// # Errors
///
/// Returns an error string when `ScanAndPopulateExtensions::Fn` returns an
/// error, prefixed with `Failed to scan and populate extensions:`.
pub async fn Fn(
	ApplicationHandle: tauri::AppHandle,

	AppState: &std::sync::Arc<ApplicationState>,
) -> Result<(), String> {
	match crate::ApplicationState::Internal::ExtensionScanner::ScanAndPopulateExtensions::Fn(
		ApplicationHandle.clone(),

		&AppState.Extension,
	)
	.await
	{
		Ok(()) => {
			dev_log!(
				"extensions",

				"[Extensions] [Populate] Extensions scanned and populated successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!("extensions", "error: [Extensions] [Populate] Failed: {}", e);

			Err(format!("Failed to scan and populate extensions: {}", e))
		},
	}
}

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
