//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileReadNative
//!
//! ## What this is
//!
//! Wire method `file:read` / `file:readFile` returning `{ buffer: number[] }`
//! so VS Code's `DiskFileSystemProviderClient` can `VSBuffer.wrap()` it; the
//! explicit byte array preserves the Blob worker round-trip shape.
//!
//! ## What it refuses
//!
//! - Missing path: `"Missing file path"`; not-found and other read failures
//!   return distinct formatted errors.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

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
