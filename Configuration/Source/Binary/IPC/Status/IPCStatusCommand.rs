//! # LibraryMountain::Binary::IPC::Status::IPCStatusCommand: IPC status command
//!
//! ## Contract
//!
//! - `MountainGetIPCStatus(app_handle) -> Result<Value, String>`: returns the
//!   current IPC server status, connection state and operational metrics by
//!   delegating to `StatusReporter::Command::Status`.
//! - Refuses status failures with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not compute status locally; delegates to the status reporter.

/// Returns the current IPC server status, including connection state and
/// operational metrics.
///
/// # Errors
///
/// Returns an error if the status cannot be retrieved.
#[tauri::command]
pub async fn MountainGetIPCStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {

	crate::IPC::StatusReporter::Command::Status::mountain_get_ipc_status(
		app_handle,
	)
	.await
}

use serde_json::Value;

use tauri::AppHandle;
