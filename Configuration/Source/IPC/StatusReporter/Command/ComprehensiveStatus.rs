//! # Mountain::IPC::StatusReporter::Command::ComprehensiveStatus: status
//!
//! ## Contract
//!
//! - `mountain_get_comprehensive_status(app_handle)` `->
//!   Result<ComprehensiveStatusReport, String>`: builds a report from
//!   `Reporter::Generate::Report::Fn`, `Reporter::Read::Performance::Fn` and
//!   `Reporter::Read::Health::Fn` with a millisecond timestamp.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//! - `MUST` propagate report, performance and health read errors as strings.
//!
//! ## Limits
//!
//! - Does not cache or validate the assembled report; each call generates a
//!   fresh basic status.
//! - The function name is a Tauri wire command pinned by Sky.

use std::time::SystemTime;

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		ComprehensiveStatusReport::Struct as ComprehensiveStatusReport,
		Reporter::{Generate, Read, Struct as Reporter},
	},
	dev_log,
};

/// Tauri command that assembles a basic, health and performance status report.
///
/// # Errors
/// Returns a string error when the reporter is absent or any report read
/// fails.
#[tauri::command]
pub async fn mountain_get_comprehensive_status(
	app_handle:tauri::AppHandle,
) -> Result<ComprehensiveStatusReport, String> {
	dev_log!("lifecycle", "Tauri command: get_comprehensive_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			let BasicStatus = Generate::Report::Fn(&StatusReporter).await?;

			let PerformanceMetrics = Read::Performance::Fn(&StatusReporter)?;

			let HealthStatus = Read::Health::Fn(&StatusReporter)?;

			Ok(ComprehensiveStatusReport {
				basic_status:BasicStatus,
				health_status:HealthStatus,
				performance_metrics:PerformanceMetrics,
				timestamp:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
			})
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
