//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Validate_Field: Validate_Field

/// Rejects an empty, whitespace-padded, dot-only, separator-bearing, reserved
/// or overlong manifest field. Publisher, name and version become one
/// directory name under the install root, so a value carrying `/`, `\`, `..`
/// or a Windows-reserved character must never reach `Path::join`.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Field:&'static str,
	Value:&str,
) -> Result<(), InstallError::ContractInstallError> {
	match Hosted::ExtensionCompatibility::VSIX::Validate_Field::Fn(Field, Value) {
		Ok(()) => Ok(()),

		Err(_) => Err(InstallError::ContractInstallError::ManifestFieldInvalid(Field)),
	}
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
