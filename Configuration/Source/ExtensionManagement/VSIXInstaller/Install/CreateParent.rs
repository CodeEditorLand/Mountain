//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::CreateParent: CreateParent

/// Creates the parent directory of the install path when present.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	InstalledAt: &Path,
) -> Result<(), InstallError::ContractInstallError> {
	match InstalledAt.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent).map_err(|Error| {
				InstallError::ContractInstallError::FilesystemIO(
					Error.to_string(),
				)
			})?;
		},

		None => {},
	}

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
