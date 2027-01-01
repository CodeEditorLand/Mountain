//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::ApplySpecificUpdate: stage a specific installer
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `update:_applySpecificUpdate`; reads the package path from slot 0 (a
//!   plain path, `fsPath`, `path` or `file://` external), verifies it is an
//!   existing file, copies it into the update cache when it is not already
//!   there, verifies the staged package (containment, non-empty, optional
//!   `.sha256` sidecar and platform code signature) and opens it with the
//!   platform opener; returns `{ applied: true, packagePath }`.
//! - `MUST` stage a path outside the cache under its own file name in
//!   `Cache_Directory()` so the staged package is verified and opened from the
//!   cache (mechanism: `Is_Cached` + `tokio::fs::copy`).
//! - Refuses a missing or empty path, a path that is not a readable file, and a
//!   cache/copy failure with error strings, and refuses a staged package that
//!   fails verification or whose opener rejects it (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Opens the staged installer detached and returns without waiting for the
//!   install; it does not quit the app (the developer "Apply Update from File"
//!   action leaves the installer to close/replace the running build).
//! - Does not compare the specific package's version with the running build (a
//!   same-version reinstall is allowed), does not verify the package type and
//!   relies on the optional `.sha256` sidecar for checksum verification and on
//!   `Verify_Installer`'s platform code signature verification (Authenticode,
//!   Gatekeeper/pkgutil, or Linux detached `.asc`/`.sig`).

/// Stages the package named by slot 0, verifies and opens it, and returns its
/// cache path.
///
/// # Errors
///
/// Returns an error string when slot 0 is missing or unreadable, when it is
/// not a file, or when the cache directory or copy fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let PackagePath = Arguments
		.first()
		.and_then(|Argument| {
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
				Argument,
			)
			.ok()
		})
		.ok_or_else(|| {
			"update:_applySpecificUpdate requires package path in slot 0"
				.to_string()
		})?;

	let Package = std::path::PathBuf::from(&PackagePath);

	if !tokio::fs::metadata(&Package)
		.await
		.map_err(|Error| {
			format!(
				"update:_applySpecificUpdate: {} is not readable: {Error}",

				Package.display()
			)
		})?
		.is_file()

	{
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

		let Target = Directory.join(Package.file_name().ok_or_else(|| {
			format!(
				"update:_applySpecificUpdate: {} has no file name",

				Package.display()
			)
		})?);

		tokio::fs::copy(&Package, &Target).await.map_err(|Error| {
			format!(
				"update:_applySpecificUpdate: staging {} failed: {Error}",

				Package.display()
			)
		})?;

		Target
	};

	Open_Installer_Path(&Staged)?;

	Ok(json!({
		"applied": true,
		"packagePath": Staged.to_string_lossy(),
	}))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::UserData::Update::Shared::{
	Cache::{
		Cache_Directory::Fn as Cache_Directory,
		Is_Cached::Fn as Is_Cached,
	},
	Installer::Open_Installer_Path::Fn as Open_Installer_Path,
};
