//! # LibraryMountain::IPC::StatusReporter::Command::ComprehensiveStatus: tauri command that assembles a basic, health and performance status report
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

/// Tauri command that assembles a basic, health and performance status report.
///
/// # Errors
/// Returns a string error when the reporter is absent or any report read
/// fails.
#[tauri::command]
pub async fn mountain_get_comprehensive_status(
	app_handle: tauri::AppHandle,
) -> Result<ComprehensiveStatusReport, String> {
	dev_log!("lifecycle", "Tauri command: get_comprehensive_status");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => {
			let BasicStatus = Generate::Report::Fn(&StatusReporter).await?;

			let PerformanceMetrics = Read::Performance::Fn(&StatusReporter)?;

			Ok(ComprehensiveStatusReport {
				basic_status: BasicStatus,
				health_status: Read::Health::Fn(&StatusReporter)?,
				performance_metrics: PerformanceMetrics,
				timestamp: Hosted::Time::Now_Millis::Fn(),
			})
		},

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		ComprehensiveStatusReport::ReportComprehensiveStatusReport as ComprehensiveStatusReport,
		Reporter::{Generate, Read, StatusReporterReporter as Reporter},
	},
	dev_log,
};
