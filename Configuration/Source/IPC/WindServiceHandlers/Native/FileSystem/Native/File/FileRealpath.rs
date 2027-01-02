//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRealpath: canonicalizes a path and returns it as a URI component object
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: canonicalizes `Arguments[0]`
//!   through the shared `Hosted::File::Reads::Canonical::Resolve` owner and returns a
//!   VS Code URI payload (`$mid: 1`).
//! - Refuses a missing path (`"Missing path"`) and canonicalization failures as
//!   `Err(String)` (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Requires the path to exist; canonicalization resolves symlinks.
//! - The URI encoding belongs to `VSCode/base/common/uri/URI/file::Fn`.

/// Canonicalizes a path and returns it as a URI component object.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or
/// canonicalization fails.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Path = extract_path_from_arg(Arguments.get(0).ok_or("Missing path")?)?;

	let Canonical = {
		let Blocking_Path = Path.clone();

		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Normal,
			move || {
				Hosted::File::Reads::Canonical::Resolve(std::path::Path::new(
					&Blocking_Path,
				))
			},
		)
		.await
		.await
		.map_err(|E| format!("Failed to realpath: {} ({})", Path, E))?
		.map_err(|E| format!("Failed to realpath: {} ({})", Path, E))?
	};

	Ok(URIFromFilePath(Canonical.to_string_lossy()))
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	VSCode::base::common::uri::URI::file::Fn as URIFromFilePath,
};
