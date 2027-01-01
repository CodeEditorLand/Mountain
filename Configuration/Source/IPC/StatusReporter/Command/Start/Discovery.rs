//! # LibraryMountain::IPC::StatusReporter::Command::Start::Discovery: start discovery
//!
//! ## Contract
//!
//! - `mountain_start_service_discovery(app_handle) -> Result<(), String>`:
//!   hands the `Reporter` in app state to `Reporter::Start::Discovery::Fn`,
//!   which spawns the periodic discovery loop.
//! - Refuses a missing `Reporter` in app state (mechanism: `match` on
//!   `try_state` returns `Err("StatusReporter not found in application
//!   state")`).
//!
//! ## Limits
//!
//! - Loop pacing, cloning and error logging belong to
//!   `Reporter::Start::Discovery::Fn`.
//! - The function name is a Tauri wire command pinned by Sky.

/// Tauri command that starts the periodic service-discovery loop.
///
/// # Errors
/// Returns a string error when the reporter is absent from app state or the
/// loop cannot be started.
#[tauri::command]
pub async fn mountain_start_service_discovery(
	app_handle: tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: start_service_discovery");

	match app_handle.try_state::<Reporter>() {
		Some(StatusReporter) => Start::Discovery::Fn(&StatusReporter).await,

		None => {
			Err("StatusReporter not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::StatusReporter::Reporter::{
		Start,
		StatusReporterReporter as Reporter,
	},
	dev_log,
};
