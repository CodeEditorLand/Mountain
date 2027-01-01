//! # LibraryMountain::Binary::IPC::Status::IPCStatusHistoryCommand: IPC status history command
//!
//! ## Contract
//!
//! - `MountainGetIPCStatusHistory(app_handle) -> Result<Value, String>`:
//!   retrieves historical IPC status data by delegating to
//!   `StatusReporter::Command::History`.
//! - Refuses history failures with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not paginate or filter the history locally.

/// Returns historical IPC status data for analysis and monitoring.
///
/// # Errors
///
/// Returns an error if the history cannot be retrieved.
#[tauri::command]
pub async fn MountainGetIPCStatusHistory(
	app_handle:AppHandle,
) -> Result<Value, String> {

	crate::IPC::StatusReporter::Command::History::mountain_get_ipc_status_history(app_handle).await
}

use serde_json::Value;

use tauri::AppHandle;
