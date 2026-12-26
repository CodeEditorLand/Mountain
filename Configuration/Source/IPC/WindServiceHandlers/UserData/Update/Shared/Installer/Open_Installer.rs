//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Open_Installer::Fn: Open_Installer

/// Open the highest-version cached installer after verifying it and checking
/// that its parsed version is newer than the running build.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer than `Current_Version`, verification fails, or the
/// platform opener rejects it.
pub fn Fn() -> Result<PathBuf, String> {

	let Installer =
		super::super::Cache::Cached_Installer::Fn().ok_or_else(|| {
			format!(
				"update: no downloaded installer in {}",

				super::super::Cache::Cache_Directory::Fn().display()
			)
		})?;

	super::Verify_Installer::Fn(&Installer)?;

	if let Some(Version) = Installer
		.file_name()
		.and_then(|Name| Name.to_str())
		.and_then(super::super::Version::Version_From_Name::Fn)

	{
		if !matches!(
			super::super::Version::Compare_Version::Fn(
				&Version,

				&super::super::Contract::Current_Version::Fn()
			),

			Ordering::Greater
		) {
			return Err(format!(
				"update: cached installer {} version {} is not newer than {}",

				Installer.display(),

				Version,

				super::super::Contract::Current_Version::Fn()
			));
		}
	}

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

use sha2::Digest;
