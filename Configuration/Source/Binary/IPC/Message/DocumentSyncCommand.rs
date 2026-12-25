//! # LibraryMountain::Binary::IPC::Message::DocumentSyncCommand: document sync commands
//!
//! ## Contract
//!
//! - `MountainAddDocumentForSync::MountainAddDocumentForSync(app_handle,
//!   document_data) -> Result<Value, String>`: reads string `document_id` and
//!   `file_path` from `document_data`, registers the document through
//!   `WindAdvancedSync` and returns `Value::Null`.
//! - `MountainGetSyncStatus::MountainGetSyncStatus(app_handle) -> Result<Value,
//!   String>`: returns the serialised sync status, or `Value::Null` when
//!   serialisation fails.
//! - Refuses missing `document_id` or `file_path` with `"Missing document_id"`
//!   or `"Missing file_path"` (mechanism: `ok_or_else` on `as_str`); sync
//!   failures return error strings (mechanism: `Result`, `map_err`).
//!
//! ## Limits
//!
//! - Does not check that `file_path` exists or is readable.
//! - A status serialisation failure yields `null` rather than an error.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Registers a document for synchronisation.
pub mod MountainAddDocumentForSync;

/// Returns the current document synchronisation status.
pub mod MountainGetSyncStatus;
