//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::UninstallExtension: UninstallExtension

/// Delete the install directory. Returns `Ok` if the path was already absent.
///
/// # Errors
///
/// Returns `InstallError::Enum::FilesystemIO` when removal fails.
pub fn Fn(InstallDir:&Path) -> Result<(), InstallError::Enum> {
	if !InstallDir.exists() {
		dev_log!(
			"extensions",
			"[VSIXInstaller] Uninstall skipped - {} already absent",
			InstallDir.display()
		);

		return Ok(());
	}

	fs::remove_dir_all(InstallDir)
		.map_err(|Error| InstallError::Enum::FilesystemIO(Error.to_string()))?;

	dev_log!(
		"extensions",
		"[VSIXInstaller] Uninstalled {}",
		InstallDir.display()
	);

	Ok(())
}

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use sha2::{Digest as _, Sha256};
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
