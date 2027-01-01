//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::UninstallExtension: UninstallExtension

/// Delete the install directory, or a corrupt regular-file install slot.
/// Returns `Ok` if the path was already absent.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::FilesystemIO` when removal
/// fails.
pub fn Fn(InstallDir: &Path) -> Result<(), InstallError::ContractInstallError> {
	if !InstallDir.exists() {
		dev_log!(
			"extensions",
			"[VSIXInstaller] Uninstall skipped - {} already absent",
			InstallDir.display()
		);

		return Ok(());
	}

	// A valid install is a directory, but a corrupt slot (for example a
	// partial download that was placed at the install path) can be a regular
	// file. `remove_dir_all` refuses those with NotADirectory; remove the file
	// itself instead so an uninstall of a corrupt slot still succeeds.
	let Result = if InstallDir.is_dir() {
		fs::remove_dir_all(InstallDir)
	} else {
		fs::remove_file(InstallDir)
	};

	Result.map_err(|Error| {
		InstallError::ContractInstallError::FilesystemIO(Error.to_string())
	})?;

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
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::VSIXInstaller::Contract::InstallError,
	dev_log,
};
