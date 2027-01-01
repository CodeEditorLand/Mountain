//! # LibraryMountain::IPC::StatusReporter::Command::HealthCheck: health-check command
//!
//! ## Contract
//!
//! - `mountain_perform_health_check(app_handle) ->` `Result<HealthMonitor,
//!   String>`: runs `Reporter::Check::Health::Fn`, then reads the score it just
//!   wrote with `Reporter::Read::Health::Fn`.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//! - `MUST` propagate check and read errors as strings.
//!
//! ## Limits
//!
//! - Scoring semantics belong to `Reporter::Check::Health::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that runs a health check and returns the resulting monitor.
///
/// # Errors
/// Returns a string error when the reporter is absent, the check fails or the
/// monitor cannot be read.
#[tauri::command]
pub async fn mountain_perform_health_check(
	app_handle: tauri::AppHandle,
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

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		HealthMonitor::HealthHealthMonitorRow as HealthMonitor,
		Reporter::{Check, Read, StatusReporterReporter as Reporter},
	},
	dev_log,
};
