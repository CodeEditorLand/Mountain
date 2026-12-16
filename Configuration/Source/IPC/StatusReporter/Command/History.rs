//! # mountain_get_ipc_status_history: the report ring
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::ReadReportHistory::Fn` and serialise the last-100 ring.
//!
//! ## What it refuses
//!
//! - A second copy of the read: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Read, Struct as Reporter},
	dev_log,
};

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
