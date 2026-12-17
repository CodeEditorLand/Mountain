//! # Mountain::IPC::StatusReporter::Command::ComprehensiveStatus
//!
//! ## What this is
//!
//! Tauri command `mountain_get_comprehensive_status`: assembles a
//! `ComprehensiveStatusReport` (basic status + performance metrics + health +
//! millisecond timestamp) in one call.
//!
//! ## What it refuses
//!
//! - Missing `Reporter` state: `"StatusReporter not found in application
//!   state"`; report read errors propagate as strings.

use std::time::SystemTime;

use tauri::Manager;

use crate::{
	IPC::StatusReporter::{
		ComprehensiveStatusReport::Struct as ComprehensiveStatusReport,
		Reporter::{Generate, Read, Struct as Reporter},
	},
	dev_log,
};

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
				performance_metrics:PerformanceMetrics,
				health_status:HealthStatus,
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
