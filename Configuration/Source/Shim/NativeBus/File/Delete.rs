//! # LibraryMountain::Shim::NativeBus::File::Delete: delete a path
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: deletes the file or directory tree at
//!   arg 0; a missing path succeeds silently.
//!
//! ## Limits
//!
//! - Returns `Err` when the path is missing or invalid, or removal fails.

/// Deletes the file or directory tree at arg 0; a missing path succeeds
/// silently.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or removal fails.
pub(in super::super) async fn Fn(args: &[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:delete missing path")?)?;

	dev_log!("nativebus", "file:delete {}", path);

	match tokio::fs::metadata(&path).await.ok() {
		Some(meta) => {
			if meta.is_dir() {
				tokio::fs::remove_dir_all(&path).await.map_err(|e| {
					format!("file:delete dir failed for {}: {}", path, e)
				})?;
			} else {
				tokio::fs::remove_file(&path).await.map_err(|e| {
					format!("file:delete file failed for {}: {}", path, e)
				})?;
			}
		},

		None => {},
	}

	// If the file doesn't exist, silently succeed (idempotent delete)

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Shim:NativeBus",
		),
	)
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path,
	dev_log,
};
