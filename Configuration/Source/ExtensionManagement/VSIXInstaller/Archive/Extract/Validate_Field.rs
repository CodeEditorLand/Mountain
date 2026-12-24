//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Validate_Field: Validate_Field

/// Rejects an empty, whitespace-padded, dot-only, separator-bearing, reserved
/// or overlong manifest field. Publisher, name and version become one
/// directory name under the install root, so a value carrying `/`, `\`, `..`
/// or a Windows-reserved character must never reach `Path::join`.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(Field:&'static str, Value:&str) -> Result<(), InstallError::Enum> {
	if Value.is_empty()
		|| Value.trim() != Value
		|| Value == "."
		|| Value == ".."
	{
		return Err(InstallError::Enum::ManifestFieldInvalid(Field));
	}

	if Value.chars().any(|Character| {
		Character.is_control()
			|| matches!(
				Character,
				'/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
			)
	}) {
		return Err(InstallError::Enum::ManifestFieldInvalid(Field));
	}

	if Value.len() > 200 || Value.ends_with('.') {
		return Err(InstallError::Enum::ManifestFieldInvalid(Field));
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
use sha2::{Digest as _, Sha256};
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
