//! # LibraryMountain::Binary::Register::StatusReporterRegister: status reporter
//!
//! ## Contract
//!
//! - `StatusReporterRegister(<ApplicationHandle>, <RunTime>) -> Result<(),
//!   String>`: initialises IPC status reporting (connection status tracking,
//!   history, real-time updates, subscriptions) via `InitializeStatusReporter`.
//! - Refuses an initialisation failure: logged and returned as `Err("Failed to
//!   initialize status reporter: <Error>")` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - `InitializeStatusReporter` currently returns `Ok(())` unconditionally, so
//!   the error branch is latent.

/// Initialises the IPC status reporter with the `ApplicationRunTime`.
///
/// # Errors
///
/// Returns `Err("Failed to initialize status reporter: <Error>")` when
/// `InitializeStatusReporter` fails; the error is also logged.
pub fn StatusReporterRegister(
	ApplicationHandle:&tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,
) -> Result<(), String> {

	match InitializeStatusReporter(ApplicationHandle, RunTime) {
		Ok(()) => {
			dev_log!(
				"lifecycle",

				"[IPC] [StatusReporter] Status reporter initialized \
				 successfully."
			);

			Ok(())
		},

		Err(e) => {
			dev_log!(
				"lifecycle",

				"error: [IPC] [StatusReporter] Failed to initialize: {}",

				e
			);

			Err(format!("Failed to initialize status reporter: {}", e))
		},
	}
}

use std::sync::Arc;

use crate::{
	IPC::StatusReporter::Report::InitializeStatusReporter::InitializeStatusReporter,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
