//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::BuildDescription: BuildDescription

/// Parses the installed `package.json` into a description DTO, stamping
/// `ExtensionLocation`, `Identifier` and `IsBuiltin = false`.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	InstalledAt:&Path,
) -> Result<ExtensionDescriptionStateDTO, InstallError::Enum> {
	let ManifestPath = InstalledAt.join("package.json");

	let Raw = fs::read_to_string(&ManifestPath)
		.map_err(|Error| InstallError::Enum::ManifestMissing(Error.to_string()))?;

	let mut ManifestValue:Value = serde_json::from_str(&Raw)
		.map_err(|Error| InstallError::Enum::ManifestMissing(Error.to_string()))?;

	let mut Description:ExtensionDescriptionStateDTO =
		serde_json::from_value(ManifestValue.clone()).map_err(|Error| {
			InstallError::Enum::ManifestMissing(Error.to_string())
		})?;

	// Canonical DTO value: a `file://` URL string without a trailing slash
	// (never null), matching `Scanner` and `LoadFromCache`.
	Description.ExtensionLocation = Value::String(
		crate::VSCode::base::common::uri::URI::file::URL::Fn(InstalledAt),
	);

	if Description.Identifier == Value::Null
		|| Description.Identifier == Value::Object(Default::default())
	{
		let Identifier = if Description.Publisher.is_empty() {
			Description.Name.clone()
		} else {
			format!("{}.{}", Description.Publisher, Description.Name)
		};

		Description.Identifier = serde_json::json!({ "value": Identifier });
	}

	Description.IsBuiltin = false;

	if Description.TargetPlatform.is_none() {
		Description.TargetPlatform = ManifestValue
			.get("__metadata")
			.and_then(|Metadata| Metadata.get("targetPlatform"))
			.and_then(Value::as_str)
			.and_then(Normalise_Platform::Fn);
	}

	if Description.InstalledTimestamp.is_none() {
		Description.InstalledTimestamp = ManifestValue
			.get("__metadata")
			.and_then(|Metadata| Metadata.get("installedTimestamp"))
			.and_then(Value::as_u64);
	}

	// The `let _ = &mut ManifestValue` binding is a no-op; it does not
	// re-serialise anything.
	let _ = &mut ManifestValue;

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
use sha2::{Digest as _, Sha256};
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::VSIXInstaller::Archive::Extract::Normalise_Platform;
use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
