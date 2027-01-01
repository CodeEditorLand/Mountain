//! # LibraryMountain::Binary::IPC::Message::DocumentSyncCommand::MountainAddDocumentForSync: register document
//!
//! ## Contract
//!
//! - `MountainAddDocumentForSync(app_handle, document_data) -> Result<Value,
//!   String>`: reads string `document_id` and `file_path` from `document_data`,
//!   registers the document through `WindAdvancedSync` and returns
//!   `Value::Null`.
//!
//! ## Limits
//!
//! - Does not check that `file_path` exists or is readable.

/// Registers a document for synchronisation and returns `null`.
///
/// # Errors
///
/// Returns an error if `document_id` or `file_path` is missing or not a
/// string, or if registration fails.
#[tauri::command]
pub async fn MountainAddDocumentForSync(
	app_handle: AppHandle,

	document_data: Value,
) -> Result<Value, String> {
	crate::IPC::WindAdvancedSync::Commands::MountainAddDocumentForSync::mountain_add_document_for_sync(
		app_handle,

		document_data["document_id"]
			.as_str()
			.ok_or_else(|| {
				dev_log!(
					"ipc",

					"error: [IPC] [Sync] Missing document_id in document_data"
				);

				"Missing document_id"
			})?
			.to_string(),

		document_data["file_path"]
			.as_str()
			.ok_or_else(|| {
				dev_log!(
					"ipc",

					"error: [IPC] [Sync] Missing file_path in document_data"
				);

				"Missing file_path"
			})?
			.to_string(),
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

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;
