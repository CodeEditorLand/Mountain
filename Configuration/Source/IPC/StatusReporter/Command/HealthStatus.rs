//! # Mountain::IPC::StatusReporter::Command::HealthStatus
//!
//! ## What this is
//!
//! Tauri command `mountain_get_health_status`: returns the current
//! `HealthMonitor::Struct` (score + active issues) from the `Reporter` app
//! state.
//!
//! ## What it refuses
//!
//! - Missing `Reporter` state: returns the error `"StatusReporter not found in
//!   application state"`.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::Struct as HealthMonitor,
		Reporter::{Read, Struct as Reporter},
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_health_status(
	app_handle:tauri::AppHandle,
) -> Result<HealthMonitor, String> {
	dev_log!("lifecycle", "Tauri command: get_health_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Read::Health::Fn(&StatusReporter),

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
