//! # LibraryMountain::Shim::NativeBus::File::Read: read a file as base64
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: reads the file at arg 0 and returns
//!   `{ "buffer": "<base64>" }`.
//!
//! ## Limits
//!
//! - Returns `Err` when the path is missing or invalid, or the read fails.

/// Reads the file at arg 0 and returns `{ "buffer": "<base64>" }`.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or the read fails.
pub(in super::super) async fn Fn(args:&[Value]) -> Result<Value, String> {

	let path = extract_path(args.first().ok_or("file:read missing path")?)?;

	dev_log!("nativebus", "file:read {}", path);

	Ok(json!({ "buffer": B64.encode(&tokio::fs::read(&path)
		.await
		.map_err(|e| format!("file:read failed for {}: {}", path, e))?) }))
}

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path,
	dev_log,
};
