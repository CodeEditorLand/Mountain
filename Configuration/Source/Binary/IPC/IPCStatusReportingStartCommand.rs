//! # Mountain::Binary::IPC::IPCStatusReportingStartCommand
//!
//! ## What this is
//!
//! Tauri command `MountainStartIPCStatusReporting`: starts periodic IPC status
//! reporting with the default 60-second interval by delegating to
//! `StatusReporter::Command::Start::Report`.
//!
//! ## What it refuses
//!
//! - Nothing locally: start failures propagate as strings.

use serde_json::Value;
use tauri::AppHandle;

/// Start IPC status reporting.
///
/// Enables periodic IPC status reporting for monitoring.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns confirmation JSON, or an error string.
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
