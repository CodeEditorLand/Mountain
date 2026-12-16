//! # mountain_perform_health_check: a health pass
//!
//! ## What this is
//!
//! One Tauri command: run `Reporter::PerformHealthCheck::Fn`, then read the
//! score it just wrote with `Reporter::ReadHealthStatus::Fn`.
//!
//! ## What it refuses
//!
//! - A second copy of the scoring: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::Struct as HealthMonitor,
		Reporter::{Check, Read, Struct as Reporter},
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_perform_health_check(
	app_handle:tauri::AppHandle,
) -> Result<HealthMonitor, String> {
	dev_log!("lifecycle", "Tauri command: perform_health_check");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			Check::Health::Fn(&StatusReporter).await?;

			Read::Health::Fn(&StatusReporter)
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
