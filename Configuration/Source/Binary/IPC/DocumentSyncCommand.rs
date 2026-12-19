//! # Mountain::Binary::IPC::DocumentSyncCommand: document sync commands
//!
//! ## Contract
//!
//! - `MountainAddDocumentForSync(app_handle, document_data) -> Result<Value,
//!   String>`: reads string `document_id` and `file_path` from `document_data`,
//!   registers the document through `WindAdvancedSync` and returns
//!   `Value::Null`.
//! - `MountainGetSyncStatus(app_handle) -> Result<Value, String>`: returns the
//!   serialised sync status, or `Value::Null` when serialisation fails.
//! - Refuses missing `document_id` or `file_path` with `"Missing document_id"`
//!   or `"Missing file_path"` (mechanism: `ok_or_else` on `as_str`); sync
//!   failures return error strings (mechanism: `Result`, `map_err`).
//!
//! ## Limits
//!
//! - Does not check that `file_path` exists or is readable.
//! - A status serialisation failure yields `null` rather than an error.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

/// Registers a document for synchronisation and returns `null`.
///
/// # Errors
///
/// Returns an error if `document_id` or `file_path` is missing or not a
/// string, or if registration fails.
#[tauri::command]
pub async fn MountainAddDocumentForSync(
	app_handle:AppHandle,

	document_data:Value,
) -> Result<Value, String> {
	let DocumentID = document_data["document_id"]
		.as_str()
		.ok_or_else(|| {
			dev_log!(
				"ipc",
				"error: [IPC] [Sync] Missing document_id in document_data"
			);

			"Missing document_id"
		})?
		.to_string();

	let FilePath = document_data["file_path"]
		.as_str()
		.ok_or_else(|| {
			dev_log!(
				"ipc",
				"error: [IPC] [Sync] Missing file_path in document_data"
			);

			"Missing file_path"
		})?
		.to_string();

	crate::IPC::WindAdvancedSync::mountain_add_document_for_sync(
		app_handle, DocumentID, FilePath,
	)
	.await
	.map_err(|Error| {
		dev_log!(
			"ipc",
			"error: [IPC] [Sync] Failed to add document for sync: {}",
			Error
		);

		Error.to_string()
	})
	.map(|_| Value::Null)
}

/// Returns the current document synchronisation status as JSON.
///
/// # Errors
///
/// Returns an error if the status cannot be retrieved.
#[tauri::command]
pub async fn MountainGetSyncStatus(
	app_handle:AppHandle,
) -> Result<Value, String> {
	crate::IPC::WindAdvancedSync::mountain_get_sync_status(app_handle)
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
