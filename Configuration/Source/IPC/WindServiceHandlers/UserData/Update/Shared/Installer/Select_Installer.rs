//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Select_Installer::Fn: Select_Installer

/// Select the highest-version cached installer, verify it and require a
/// version newer than the running build when its file name carries one.
///
/// Returns the installer path and the version parsed from its file name
/// (`None` when the name carries no dotted version, which skips the
/// newer-than-running check exactly as the installer selection always did).
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, verification
/// fails, or the parsed version is not newer than `Current_Version`.
pub fn Fn() -> Result<(PathBuf, Option<String>), String> {

	let Installer =
		super::super::Cache::Cached_Installer::Fn().ok_or_else(|| {
			format!(
				"update: no downloaded installer in {}",

				super::super::Cache::Cache_Directory::Fn().display()
			)
		})?;

	super::Verify_Installer::Fn(&Installer)?;

	let Version = Installer
		.file_name()
		.and_then(|Name| Name.to_str())
		.and_then(super::super::Version::Version_From_Name::Fn);

	if let Some(Version) = &Version {
		if !matches!(
			super::super::Version::Compare_Version::Fn(
				Version,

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

	Ok((Installer, Version))
}

use std::{
	cmp::Ordering,
	path::PathBuf,
};

use serde_json::Value;
