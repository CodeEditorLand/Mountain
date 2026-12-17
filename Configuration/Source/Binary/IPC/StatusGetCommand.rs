//! # Mountain::Binary::IPC::StatusGetCommand
//!
//! ## What this is
//!
//! Tauri command `MountainIPCGetStatus`: returns the current IPC server status
//! (connections, message statistics, operational state) as JSON via
//! `TauriIPCServer::mountain_ipc_get_status`.
//!
//! ## What it refuses
//!
//! - Status lookup or serialisation failures: logged and returned as strings.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

/// Get Mountain IPC status.
///
/// This command retrieves the current status of the IPC server including
/// connection information, message statistics, and operational state.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns a JSON object containing the IPC status on success,
/// or an error string on failure.
///
/// # Errors
///
/// Returns an error if:
/// - Status cannot be retrieved from IPC server
#[tauri::command]
pub async fn MountainIPCGetStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {
	let Status =
		crate::IPC::TauriIPCServer::mountain_ipc_get_status(app_handle)
			.await
			.map_err(|Error| {
			dev_log!(
				"ipc",
				"error: [IPC] [Command] Failed to get IPC status: {}",
				Error
			);

			Error.to_string()
		})?;

	Ok(M!(serde_json::to_value(Status) |> Text)?)
}
