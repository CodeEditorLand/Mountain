//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::InstallVSIX: InstallVSIX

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
use crate::ExtensionManagement::VSIXInstaller::Contract::InstallOutcome;
use crate::ExtensionManagement::VSIXInstaller::Install::InstallVSIX_WithPlatform;

/// Open `VSIXPath` and install its payload under `InstallRoot`. On success the
/// caller receives the new identifier, install directory, and a DTO ready
/// for `ScannedExtensionCollection::AddOrUpdate`.
///
/// # Errors
///
/// Returns `InstallError::Enum` for a missing source, archive/manifest failure, a
/// missing manifest field, a rejected zip-slip entry or a filesystem failure.
pub fn Fn(
	VSIXPath:&Path,

	InstallRoot:&Path,
) -> Result<InstallOutcome::Struct, InstallError::Enum> {
	InstallVSIX_WithPlatform::Fn(VSIXPath, InstallRoot, None)
}
