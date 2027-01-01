//! # LibraryMountain::IPC::StatusReporter::Command::Status: status report command
//!
//! ## Contract
//!
//! - `mountain_get_ipc_status(app_handle) -> Result<serde_json::Value,
//!   String>`: hands the `Reporter` in app state to
//!   `Reporter::Generate::Report::Fn` and serialises the one-shot basic IPC
//!   report to JSON.
//! - Refuses a missing `Reporter` in app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//! - `MUST` propagate a report-generation error as a string.
//!
//! ## Limits
//!
//! - A serialisation failure yields `Value::Null` instead of an error.
//! - Report contents and the `IPC Server not set` refusal belong to
//!   `Reporter::Generate::Report::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that returns the current basic IPC status report as JSON.
///
/// # Errors
/// Returns a string error when the reporter is absent from app state or the
/// report cannot be generated.
#[tauri::command]
pub async fn mountain_get_ipc_status(
	app_handle: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
	dev_log!("lifecycle", "Tauri command: get_ipc_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			Generate::Report::Fn(&StatusReporter).await.map(|Report| {
				serde_json::to_value(Report).unwrap_or(serde_json::Value::Null)
			})
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{
		Generate,
		StatusReporterReporter as Reporter,
	},
	dev_log,
};
