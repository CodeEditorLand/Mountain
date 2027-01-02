//! # LibraryMountain::IPC::StatusReporter::Command::PerformanceMetrics: tauri command that returns the cached IPC performance metrics
//!
//! ## Contract
//!
//! - `mountain_get_performance_metrics(app_handle) ->`
//!   `Result<PerformanceMetrics, String>`: hands the `Reporter` in app state to
//!   `Reporter::Read::Performance::Fn` and returns its snapshot.
//! - Refuses when `Reporter` is absent from app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Returns the cached metrics only; it does not sample host resources.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that returns the cached IPC performance metrics.
///
/// # Errors
/// Returns a string error when the reporter is absent or the metrics cannot be
/// read.
#[tauri::command]
pub async fn mountain_get_performance_metrics(
	app_handle: tauri::AppHandle,
) -> Result<PerformanceMetrics, String> {
	dev_log!("lifecycle", "Tauri command: get_performance_metrics");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Read::Performance::Fn(&StatusReporter),

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		PerformanceMetrics::ReportPerformanceMetricsRow as PerformanceMetrics,
		Reporter::{Read, StatusReporterReporter as Reporter},
	},
	dev_log,
};
