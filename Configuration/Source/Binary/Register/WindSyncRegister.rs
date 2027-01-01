//! # LibraryMountain::Binary::Register::WindSyncRegister: Wind advanced sync
//!
//! ## Contract
//!
//! - `WindSyncRegister(<ApplicationHandle>, <RunTime>) -> Result<(), String>`:
//!   initialises Wind advanced sync (document sync, status tracking, update
//!   subscriptions, real-time change propagation) via
//!   `InitializeWindAdvancedSync`.
//! - Refuses an initialisation failure: logged and returned as `Err("Failed to
//!   initialize Wind advanced sync: <Error>")` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - `InitializeWindAdvancedSync` currently returns `Ok(())` unconditionally,
//!   so the error branch is latent.

/// Initialises Wind advanced sync with the `ApplicationRunTime`.
///
/// # Errors
///
/// Returns `Err("Failed to initialize Wind advanced sync: <Error>")` when
/// `InitializeWindAdvancedSync` fails; the error is also logged.
pub fn WindSyncRegister(
	ApplicationHandle:&tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,
) -> Result<(), String> {

	match InitializeWindAdvancedSync(ApplicationHandle, RunTime) {
		Ok(()) => {
			dev_log!(
				"lifecycle",

				"[IPC] [WindSync] Wind advanced sync initialized successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!(
				"lifecycle",

				"error: [IPC] [WindSync] Failed to initialize: {}",

				e
			);

			Err(format!("Failed to initialize Wind advanced sync: {}", e))
		},
	}
}

use std::sync::Arc;

use crate::{
	IPC::WindAdvancedSync::Commands::InitializeWindAdvancedSync::Fn as InitializeWindAdvancedSync,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
