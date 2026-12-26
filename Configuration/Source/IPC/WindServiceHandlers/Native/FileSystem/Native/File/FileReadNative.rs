//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: reads `Arguments[0]` with
//!   `tokio::fs::read` and returns `{ buffer: <base64> }`.
//! - Refuses a missing path (`"Missing file path"`), not-found as `"readFile:
//!   <error> resource not found (path: <path>)"`, and other read failures as
//!   `"Failed to read file: <error> (path: <path>)"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory; no streaming or size cap.
//! - Returns a base64 string, not a number array; decoding belongs to the
//!   caller.

/// Reads a whole file and returns its bytes as a base64 JSON string.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or the read fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing file path")?)?;

	dev_log!("vfs-verbose", "readFile: {}", Path);

	let Bytes = tokio::fs::read(&Path).await.map_err(|E| {
		if E.kind() == std::io::ErrorKind::NotFound {
			format!("readFile: {} resource not found (path: {})", E, Path)
		} else {
			format!("Failed to read file: {} (path: {})", E, Path)
		}
	})?;

	dev_log!("vfs-verbose", "readFile OK: {} ({} bytes)", Path, Bytes.len());

	Ok(json!({ "buffer": B64.encode(&Bytes) }))
}

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	dev_log,
};
