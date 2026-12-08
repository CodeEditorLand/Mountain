//! # mountain_get_performance_metrics: the cached metrics
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::ReadPerformanceMetrics::Fn` and return its snapshot.
//!
//! ## What it refuses
//!
//! - A second copy of the read: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		PerformanceMetrics::Struct as PerformanceMetrics,
		Reporter::{Read, Struct as Reporter},
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_performance_metrics(
	app_handle:tauri::AppHandle,
) -> Result<PerformanceMetrics, String> {
	dev_log!("lifecycle", "Tauri command: get_performance_metrics");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Read::Performance::Fn(&StatusReporter),

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
