//! `mountain_get_health_status` Tauri command - returns the
//! current `HealthMonitor::Struct` (score + active issues).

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
