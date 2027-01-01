//! # LibraryMountain::IPC::StatusReporter::Command::Start::Report: start emit loop
//!
//! ## Contract
//!
//! - `mountain_start_ipc_status_reporting(app_handle, interval_seconds) ->`
//!   `Result<serde_json::Value, String>`: hands the reporter in app state and
//!   `interval_seconds` to `Reporter::Start::Report::Fn`, which spawns the
//!   Sky-emit loop, and answers `{"interval_seconds": <interval_seconds>,
//!   "status": "started"}`.
//! - Refuses a missing `Reporter` in app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Loop pacing and error logging belong to `Reporter::Start::Report::Fn`.
//! - `interval_seconds` and `status` are the JSON response keys.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that starts the periodic IPC status-report loop.
///
/// # Errors
/// Returns a string error when the reporter is absent from app state or the
/// loop cannot be started.
#[tauri::command]
pub async fn mountain_start_ipc_status_reporting(
	app_handle: tauri::AppHandle,

	interval_seconds: u64,
) -> Result<serde_json::Value, String> {
	dev_log!("lifecycle", "Tauri command: start_ipc_status_reporting");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Start::Report::Fn(&StatusReporter, interval_seconds)
			.await
			.map(|_| {
				serde_json::json!({ "interval_seconds": interval_seconds, "status": "started" })
			}),

		None => Err("StatusReporter not found in application state".to_string()),
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{
		Start,
		StatusReporterReporter as Reporter,
	},
	dev_log,
};
