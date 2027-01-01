//! # LibraryMountain::Shim::NativeBus::File::Write: write a file
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: writes the content at arg 1 (decoded
//!   by `Utilities::BufferBytes`: string, byte array or `{ buffer }`) to the
//!   path at arg 0 and returns `null`.
//!
//! ## Limits
//!
//! - Returns `Err` when the path or contents are missing or unsupported, or the
//!   write fails.

/// Writes the content at arg 1 (decoded by `Utilities::BufferBytes`: string,
/// byte array or `{ buffer }`) to the path at arg 0 and returns `null`.
///
/// # Errors
///
/// Returns `Err` when the path or contents are missing or unsupported, or the
/// write fails.
pub(in super::super) async fn Fn(args: &[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:write missing path")?)?;

	let Bytes = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::BufferBytes::Fn(
		args.get(1).ok_or("file:write missing contents")?,
	)?;

	dev_log!("nativebus", "file:write {} ({} bytes)", path, Bytes.len());

	// Create the parent directory best-effort, like the native `file:write`
	// handler: VS Code's log service writes into `logs/<ts>/window1/output_*`
	// directories it expects the host to have created.
	if let Some(Parent) = std::path::Path::new(&path).parent() {
		tokio::fs::create_dir_all(Parent).await.ok();
	}

	tokio::fs::write(&path, &Bytes)
		.await
		.map_err(|e| format!("file:write failed for {}: {}", path, e))?;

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
