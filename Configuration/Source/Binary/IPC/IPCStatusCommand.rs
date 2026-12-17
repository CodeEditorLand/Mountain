//! # Mountain::Binary::IPC::IPCStatusCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetIPCStatus`: returns current IPC server status,
//! connection state and operational metrics by delegating to
//! `StatusReporter::Command::Status`.
//!
//! ## What it refuses
//!
//! - Nothing locally: status errors propagate as strings.

use serde_json::Value;
use tauri::AppHandle;

/// Get IPC status.
///
/// Retrieves the current status of the IPC system including
/// connection state and operational metrics.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns IPC status JSON, or an error string.
///
/// # Errors
///
/// Returns an error if status cannot be retrieved.
#[tauri::command]
pub async fn MountainGetIPCStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {
	crate::IPC::StatusReporter::Command::Status::mountain_get_ipc_status(
		app_handle,
	)
	.await
}
