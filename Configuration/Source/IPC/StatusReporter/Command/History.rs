//! # LibraryMountain::IPC::StatusReporter::Command::History: status history command
//!
//! ## Contract
//!
//! - `mountain_get_ipc_status_history(app_handle) ->`
//!   `Result<serde_json::Value, String>`: hands the `Reporter` in app state to
//!   `Reporter::Read::History::Fn` and serialises the last-100 report ring.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - A serialisation failure yields `Value::Null` instead of an error.
//! - Ring size and ordering belong to `Reporter::Read::History::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that returns the IPC status report ring as JSON.
///
/// # Errors
/// Returns a string error when the reporter is absent or the history cannot be
/// read.
#[tauri::command]
pub async fn mountain_get_ipc_status_history(
	app_handle:tauri::AppHandle,
) -> Result<serde_json::Value, String> {

	dev_log!("lifecycle", "Tauri command: get_ipc_status_history");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			Read::History::Fn(&StatusReporter).map(|History| {
				serde_json::to_value(History).unwrap_or(serde_json::Value::Null)
			})
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Read, StatusReporterReporter as Reporter},
	dev_log,
};
