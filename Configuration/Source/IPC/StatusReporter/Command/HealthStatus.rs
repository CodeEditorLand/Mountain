//! # LibraryMountain::IPC::StatusReporter::Command::HealthStatus: returns the cached health monitor
//!
//! ## Contract
//!
//! - `mountain_get_health_status(app_handle) ->` `Result<HealthMonitor,
//!   String>`: returns the current `HealthMonitor::HealthHealthMonitorRow` from
//!   `Reporter::Read::Health::Fn`.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Reads the cached monitor only; it does not run a health check.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that returns the cached health monitor.
///
/// # Errors
/// Returns a string error when the reporter is absent or the monitor cannot be
/// read.
#[tauri::command]
pub async fn mountain_get_health_status(
	app_handle: tauri::AppHandle,
) -> Result<HealthMonitor, String> {
	dev_log!("lifecycle", "Tauri command: get_health_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Read::Health::Fn(&StatusReporter),

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::HealthHealthMonitorRow as HealthMonitor,
		Reporter::{Read, StatusReporterReporter as Reporter},
	},
	dev_log,
};
