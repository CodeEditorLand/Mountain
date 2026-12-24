//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Read::ReadStringField: ReadStringField

/// Returns a non-empty string field from a manifest value.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Manifest:&Value,

	Field:&'static str,
) -> Result<String, InstallError::Enum> {
	Manifest
		.get(Field)
		.and_then(|Value| Value.as_str())
		.filter(|Value| !Value.is_empty())
		.map(str::to_owned)
		.ok_or(InstallError::Enum::ManifestFieldMissing(Field))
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
