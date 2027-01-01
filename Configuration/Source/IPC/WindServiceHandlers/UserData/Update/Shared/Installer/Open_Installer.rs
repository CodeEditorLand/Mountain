//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Open_Installer::Fn: Open_Installer

/// Open the highest-version cached installer after `Select_Installer` has
/// verified it and checked that its parsed version is newer than the running
/// build.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer than `Current_Version`, verification fails, or the
/// platform opener rejects it.
pub fn Fn() -> Result<PathBuf, String> {

	let (Installer, _Version) = super::Select_Installer::Fn()?;

	open::that_detached(&Installer).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Installer.display())
	})?;

	Ok(Installer)
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
