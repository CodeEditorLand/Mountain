//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Open_Installer_Path::Fn: Open_Installer_Path

/// Verify a specific cache path (without a version comparison) and open it.
///
/// Used by `_applySpecificUpdate` after the caller's package is staged in the
/// cache, so a user-chosen reinstall of the same version is allowed while
/// containment, the optional checksum sidecar and the platform code signature
/// (`Common::Domain::PlatformSignature::Verify::Fn`) still apply.
///
/// # Errors
///
/// Returns `Err(String)` when verification fails or the platform opener
/// rejects the path.
pub fn Fn(Path: &Path) -> Result<(), String> {
	super::Verify_Installer::Fn(Path)?;

	open::that_detached(Path).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Path.display())
	})?;

	Ok(())
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
