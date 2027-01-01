//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest: ReadFullManifest

/// Read the full `extension/package.json` from a `.vsix` without extracting
/// the archive to disk. Used by the IPC `extensions:getManifest` handler so
/// the "Install from VSIX..." preview dialog and drag-and-drop flow can inspect
/// a manifest before the user confirms installation.
/// The returned value is the raw parsed JSON (`serde_json::Value`) - callers
/// can project it into VS Code's `IExtensionManifest` shape. No NLS bundle
/// resolution is performed here (the renderer only needs publisher/name/
/// version/displayName for the preview UI, and NLS keys would require
/// unpacking `package.nls.json` from the archive too).
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::ArchiveRead` when the archive cannot be opened
/// and `InstallError::ContractInstallError::ManifestMissing` when the manifest is absent,
/// unreadable or not valid JSON.
pub fn Fn(VSIXPath:&Path) -> Result<Value, InstallError::ContractInstallError> {
	let mut Archive =
		ZipArchive::new(File::open(VSIXPath).map_err(|Error| {
			InstallError::ContractInstallError::ArchiveRead(Error.to_string())
		})?)
		.map_err(|Error| InstallError::ContractInstallError::ArchiveRead(Error.to_string()))?;

	let mut Entry = Archive.by_name(ManifestEntry::Const).map_err(|Error| {
		InstallError::ContractInstallError::ManifestMissing(Error.to_string())
	})?;

	let mut Raw = String::new();

	Entry.read_to_string(&mut Raw).map_err(|Error| {
		InstallError::ContractInstallError::ManifestMissing(Error.to_string())
	})?;

	serde_json::from_str(&Raw)
		.map_err(|Error| InstallError::ContractInstallError::ManifestMissing(Error.to_string()))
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
