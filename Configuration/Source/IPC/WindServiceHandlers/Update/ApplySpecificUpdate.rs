//! # LibraryMountain::IPC::WindServiceHandlers::Update::ApplySpecificUpdate: stage a specific installer
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `update:_applySpecificUpdate`; reads the package path from slot 0 (a
//!   plain path, `fsPath`, `path` or `file://` external), verifies it is an
//!   existing file, copies it into the update cache when it is not already
//!   there and returns `{ packagePath }` for the staged installer.
//! - `MUST` stage a path outside the cache under its own file name in
//!   `Cache_Directory()` so the following `update:applyUpdate` /
//!   `update:quitAndInstall` opens this package (mechanism: `Is_Cached` +
//!   `tokio::fs::copy`).
//! - Refuses a missing or empty path, a path that is not a readable file, and
//!   a cache/copy failure with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not open or run the installer; the platform hand-off stays in
//!   `ApplyUpdate` and `QuitAndInstall`.
//! - Does not verify the package type, signature or version; any readable file
//!   is staged.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Update::Shared::{
	Cache_Directory,
	Is_Cached,
};

/// Stages the package named by slot 0 in the update cache and returns its path.
///
/// # Errors
///
/// Returns an error string when slot 0 is missing or unreadable, when it is
/// not a file, or when the cache directory or copy fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let PackagePath = Arguments
		.first()
		.and_then(|Argument| {
			crate::IPC::WindServiceHandlers::Utilities::PathExtraction::Fn(
				Argument,
			)
			.ok()
		})
		.ok_or_else(|| {
			"update:_applySpecificUpdate requires package path in slot 0"
				.to_string()
		})?;

	let Package = std::path::PathBuf::from(&PackagePath);

	let Metadata = tokio::fs::metadata(&Package).await.map_err(|Error| {
		format!(
			"update:_applySpecificUpdate: {} is not readable: {Error}",

			Package.display()
		)
	})?;

	if !Metadata.is_file() {
		return Err(format!(
			"update:_applySpecificUpdate: {} is not a file",

			Package.display()
		));
	}

	let Staged = if Is_Cached(&Package) {
		Package
	} else {
		let Directory = Cache_Directory();

		tokio::fs::create_dir_all(&Directory).await.map_err(|Error| {
			format!(
				"update: cache directory {} unavailable: {Error}",

				Directory.display()
			)
		})?;

		let Name = Package.file_name().ok_or_else(|| {
			format!(
				"update:_applySpecificUpdate: {} has no file name",

				Package.display()
			)
		})?;

		let Target = Directory.join(Name);

		tokio::fs::copy(&Package, &Target).await.map_err(|Error| {
			format!(
				"update:_applySpecificUpdate: staging {} failed: {Error}",

				Package.display()
			)
		})?;

		Target
	};

	Ok(json!({ "packagePath": Staged.to_string_lossy() }))
}
