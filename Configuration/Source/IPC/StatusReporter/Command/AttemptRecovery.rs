//! # LibraryMountain::IPC::StatusReporter::Command::AttemptRecovery: recovery command
//!
//! ## Contract
//!
//! - `mountain_attempt_recovery(app_handle) -> Result<(), String>`: hands the
//!   `Reporter` in app state to `Reporter::Attempt::Recovery::Fn`.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Recovery semantics (dispose/reinitialise, counter reset) belong to
//!   `Reporter::Attempt::Recovery::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that runs one reporter recovery attempt.
///
/// # Errors
/// Returns a string error when the reporter is absent from app state or the
/// recovery itself fails.
#[tauri::command]
pub async fn mountain_attempt_recovery(
	app_handle: tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: attempt_recovery");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Attempt::Recovery::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{
		Attempt,
		StatusReporterReporter as Reporter,
	},
	dev_log,
};
