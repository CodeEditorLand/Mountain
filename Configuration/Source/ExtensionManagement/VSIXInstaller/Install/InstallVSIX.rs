//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::InstallVSIX: InstallVSIX

/// Open `VSIXPath` and install its payload under `InstallRoot`. On success the
/// caller receives the new identifier, install directory, and a DTO ready
/// for `ScannedExtensionCollection::AddOrUpdate`.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError` for a missing source,
/// archive/manifest failure, a missing manifest field, a rejected zip-slip
/// entry or a filesystem failure.
pub fn Fn(
	VSIXPath: &Path,

	InstallRoot: &Path,
) -> Result<
	InstallOutcome::ContractInstallOutcome,
	InstallError::ContractInstallError,
> {
	InstallVSIX_WithPlatform::Fn(VSIXPath, InstallRoot, None)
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
	ExtensionManagement::VSIXInstaller::{
		Contract::{InstallError, InstallOutcome},
		Install::InstallVSIX_WithPlatform,
	},
	dev_log,
};
