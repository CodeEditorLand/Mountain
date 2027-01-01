//! # LibraryMountain::Shim::NativeBus::File::Mkdir: create a directory
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: creates the directory at arg 0 and
//!   any missing parents.
//!
//! ## Limits
//!
//! - Returns `Err` when the path is missing or invalid, or creation fails.

/// Creates the directory at arg 0 and any missing parents.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or creation fails.
pub(in super::super) async fn Fn(args: &[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:mkdir missing path")?)?;

	dev_log!("nativebus", "file:mkdir {}", path);

	tokio::fs::create_dir_all(&path)
		.await
		.map_err(|e| format!("file:mkdir failed for {}: {}", path, e))?;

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
