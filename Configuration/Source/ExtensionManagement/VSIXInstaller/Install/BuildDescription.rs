//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::BuildDescription: BuildDescription

/// Parses the installed `package.json` into a description DTO through the
/// shared `Hosted::ExtensionManifest::Parse` snapshot and
/// `ExtensionDescriptionStateDTO::ProjectManifest`, stamping
/// `ExtensionLocation`, `IsBuiltin = false`, and the install metadata from
/// `__metadata` (`targetPlatform`, `installedTimestamp`).
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	InstalledAt:&Path,
) -> Result<ExtensionDescriptionStateDTO, InstallError::ContractInstallError> {
	let ManifestPath = InstalledAt.join("package.json");

	let Raw = fs::read_to_string(&ManifestPath).map_err(|Error| {
		InstallError::ContractInstallError::ManifestMissing(Error.to_string())
	})?;

	let ManifestValue:Value = serde_json::from_str(&Raw).map_err(|Error| {
		InstallError::ContractInstallError::ManifestMissing(Error.to_string())
	})?;

	let EntryName = InstalledAt
		.file_name()
		.and_then(|Name| Name.to_str())
		.unwrap_or("unknown");

	let Parsed = Hosted::ExtensionManifest::Parse(EntryName, &ManifestValue);

	let mut Description =
		ExtensionDescriptionStateDTO::ProjectManifest(&Parsed);

	// Canonical DTO value: a `file://` URL string without a trailing slash
	// (never null), matching `Scanner` and `LoadFromCache`.
	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL::Fn(InstalledAt),
	);

	Description.IsBuiltin = false;

	Description.TargetPlatform =
		Hosted::ExtensionCompatibility::Target_Platform_From_Manifest(
			&ManifestValue,
		);

	Description.InstalledTimestamp = ManifestValue
		.pointer("/__metadata/installedTimestamp")
		.and_then(Value::as_u64);

	Ok(Description)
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
