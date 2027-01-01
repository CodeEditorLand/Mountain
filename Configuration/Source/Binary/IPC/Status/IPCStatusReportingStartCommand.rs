//! # LibraryMountain::Binary::IPC::Status::IPCStatusReportingStartCommand: start IPC status reporting
//!
//! ## Contract
//!
//! - `MountainStartIPCStatusReporting(app_handle) -> Result<Value, String>`:
//!   starts periodic IPC status reporting with a fixed 60-second interval by
//!   delegating to `StatusReporter::Command::Start::Report`.
//! - Refuses start failures with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The 60-second interval is hard-coded and not configurable through this
//!   command.

/// Starts periodic IPC status reporting at the fixed 60-second interval.
///
/// # Errors
///
/// Returns an error if reporting cannot be started.
#[tauri::command]
pub async fn MountainStartIPCStatusReporting(
	app_handle:AppHandle,
) -> Result<Value, String> {

	crate::IPC::StatusReporter::Command::Start::Report::mountain_start_ipc_status_reporting(app_handle, 60)
		.await
}

use serde_json::Value;

use tauri::AppHandle;
