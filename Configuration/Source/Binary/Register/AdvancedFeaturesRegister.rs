//! # LibraryMountain::Binary::Register::AdvancedFeaturesRegister: advanced features
//!
//! ## Contract
//!
//! - `AdvancedFeaturesRegister(<ApplicationHandle>, <RunTime>) -> Result<(),
//!   String>`: initialises IPC advanced features (performance stats, cache
//!   management, collaboration sessions) via `InitializeAdvancedFeatures`.
//! - Refuses an initialisation failure: logged and returned as `Err("Failed to
//!   initialize advanced features: <Error>")` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - `InitializeAdvancedFeatures` currently returns `Ok(())` unconditionally,
//!   so the error branch is latent.

/// Initialises the IPC advanced features with the `ApplicationRunTime`.
///
/// # Errors
///
/// Returns `Err("Failed to initialize advanced features: <Error>")` when
/// `InitializeAdvancedFeatures` fails; the error is also logged.
pub fn AdvancedFeaturesRegister(
	ApplicationHandle:&tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,
) -> Result<(), String> {

	match InitializeAdvancedFeatures(ApplicationHandle, RunTime) {
		Ok(()) => {
			dev_log!(
				"lifecycle",

				"[IPC] [AdvancedFeatures] Advanced features initialized \
				 successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!(
				"lifecycle",

				"error: [IPC] [AdvancedFeatures] Failed to initialize: {}",

				e
			);

			Err(format!("Failed to initialize advanced features: {}", e))
		},
	}
}

use std::sync::Arc;

use crate::{
	IPC::AdvancedFeatures::InitializeAdvancedFeatures::InitializeAdvancedFeatures,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
