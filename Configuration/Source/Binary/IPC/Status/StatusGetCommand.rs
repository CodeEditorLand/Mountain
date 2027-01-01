//! # LibraryMountain::Binary::IPC::Status::StatusGetCommand: IPC server status command
//!
//! ## Contract
//!
//! - `MountainIPCGetStatus(app_handle) -> Result<Value, String>`: returns the
//!   current IPC server status (connections, message statistics, operational
//!   state) as JSON via `TauriIPCServer::mountain_ipc_get_status`.
//! - Refuses status lookup or serialisation failures with logged error strings
//!   (mechanism: `map_err`, `Result`, `M!`).
//!
//! ## Limits
//!
//! - Does not filter or reshape the status payload.

/// Returns the current IPC server status, including connection information,
/// message statistics and operational state.
///
/// # Errors
///
/// Returns an error if the status cannot be retrieved or serialised.
#[tauri::command]
pub async fn MountainIPCGetStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {

	let Status =
		crate::IPC::TauriIPCServer::Server::MountainIPCGetStatus::mountain_ipc_get_status(app_handle)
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

use serde_json::Value;

use tauri::AppHandle;

use crate::dev_log;
