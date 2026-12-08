//! # mountain_start_ipc_status_reporting: start the emit loop
//!
//! ## What this is
//!
//! One Tauri command: hand the interval to
//! `Reporter::StartPeriodicReport::Fn`, which spawns the Sky-emit loop.
//!
//! ## What it refuses
//!
//! - A second copy of the loop: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Start, Struct as Reporter},
	dev_log,
};

#[tauri::command]
pub async fn mountain_start_ipc_status_reporting(
	app_handle:tauri::AppHandle,

	interval_seconds:u64,
) -> Result<serde_json::Value, String> {
	dev_log!("lifecycle", "Tauri command: start_ipc_status_reporting");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Start::Report::Fn(&StatusReporter, interval_seconds)
			.await
			.map(|_| {
				serde_json::json!({ "status": "started", "interval_seconds": interval_seconds })
			}),

		None => Err("StatusReporter not found in application state".to_string()),
	}
}
