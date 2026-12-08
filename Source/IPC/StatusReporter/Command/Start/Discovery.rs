//! # mountain_start_service_discovery: start the discovery loop
//!
//! ## What this is
//!
//! One Tauri command: hand the reporter in app state to
//! `Reporter::StartPeriodicDiscovery::Fn`, which spawns the loop paced by the
//! registry's own interval.
//!
//! ## What it refuses
//!
//! - A second copy of the loop: the work belongs to the reporter.

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{Start, Struct as Reporter},
	dev_log,
};

#[tauri::command]
pub async fn mountain_start_service_discovery(
	app_handle:tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: start_service_discovery");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Start::Discovery::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}
