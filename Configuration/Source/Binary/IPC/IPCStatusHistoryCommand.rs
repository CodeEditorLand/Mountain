//! # Mountain::Binary::IPC::IPCStatusHistoryCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetIPCStatusHistory`: retrieves historical IPC status
//! data (changes over time, metrics timeline) by delegating to
//! `StatusReporter::Command::History`.
//!
//! ## What it refuses
//!
//! - Nothing locally: history errors propagate as strings.

use serde_json::Value;
use tauri::AppHandle;

/// Get IPC status history.
///
/// Retrieves historical IPC status data for analysis and monitoring.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns history JSON, or an error string.
///
/// # Errors
///
/// Returns an error if history cannot be retrieved.
#[tauri::command]
pub async fn MountainGetIPCStatusHistory(
	app_handle:AppHandle,
) -> Result<Value, String> {
	crate::IPC::StatusReporter::Command::History::mountain_get_ipc_status_history(app_handle).await
}
