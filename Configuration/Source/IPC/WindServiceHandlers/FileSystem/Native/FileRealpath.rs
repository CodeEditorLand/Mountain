//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native::FileRealpath
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: canonicalizes `Arguments[0]` and
//!   returns a VS Code `URIComponents` (`$mid: 1`).
//! - Refuses a missing path (`"Missing path"`) and canonicalization failures as
//!   `Err(String)` (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Requires the path to exist; canonicalization resolves symlinks.
//! - The URI encoding belongs to `URIComponents::FromFilePath`.

use serde_json::Value;

use crate::IPC::{
	URIComponents::FromFilePath::Fn as URIFromFilePath,
	WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
};

/// Canonicalizes a path and returns it as a URI component object.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or
/// canonicalization fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path = extract_path_from_arg(Arguments.get(0).ok_or("Missing path")?)?;

	let Canonical = tokio::fs::canonicalize(&Path)
		.await
		.map_err(|E| format!("Failed to realpath: {} ({})", Path, E))?;

	Ok(URIFromFilePath(Canonical.to_string_lossy()))
}
