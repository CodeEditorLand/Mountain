//! # LibraryMountain::Binary::IPC::Message::DocumentSyncCommand::MountainGetSyncStatus: sync status
//!
//! ## Contract
//!
//! - `MountainGetSyncStatus(app_handle) -> Result<Value, String>`: returns the
//!   serialised sync status, or `Value::Null` when serialisation fails.
//!
//! ## Limits
//!
//! - A status serialisation failure yields `null` rather than an error.

/// Returns the current document synchronisation status as JSON.
///
/// # Errors
///
/// Returns an error if the status cannot be retrieved.
#[tauri::command]
pub async fn MountainGetSyncStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {

	crate::IPC::WindAdvancedSync::Commands::MountainGetSyncStatus::mountain_get_sync_status(app_handle)
		.await
		.map_err(|Error| {
			dev_log!(
				"ipc",

				"error: [IPC] [Sync] Failed to get sync status: {}",

				Error
			);

			Error.to_string()
		})
		.map(|Status| serde_json::to_value(Status).unwrap_or(Value::Null))
}

use serde_json::Value;

use tauri::AppHandle;

use crate::dev_log;
