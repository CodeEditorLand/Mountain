//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileReadNative
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: reads `Arguments[0]` with
//!   `tokio::fs::read` and returns `{ buffer: number[] }`.
//! - Refuses a missing path (`"Missing file path"`), not-found as `"readFile:
//!   <error> resource not found (path: <path>)"`, and other read failures as
//!   `"Failed to read file: <error> (path: <path>)"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory; no streaming or size cap.
//! - Returns a number array, not a string; decoding belongs to the caller.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

/// Reads a whole file and returns its bytes as a JSON number array.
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

	let ByteArray:Vec<Value> = Bytes.iter().map(|B| json!(*B)).collect();

	Ok(json!({ "buffer": ByteArray }))
}
