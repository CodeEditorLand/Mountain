//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Read::ReadManifestFacts: ReadManifestFacts

/// Reads publisher, name and version from the archive manifest.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	VSIXPath:&Path,
) -> Result<ManifestFacts::ContractManifestFacts, InstallError::ContractInstallError> {
	let Manifest = ReadFullManifest::Fn(VSIXPath)?;

	let Facts = Hosted::ExtensionCompatibility::VSIX::Manifest_Facts::Fn(&Manifest)
		.map_err(|Why| {
			match Why {
			Hosted::ExtensionCompatibility::Answer::Refusal::Enum::ManifestFieldMissing {
				Field,
			} => InstallError::ContractInstallError::ManifestFieldMissing(Field),

			Hosted::ExtensionCompatibility::Answer::Refusal::Enum::ManifestFieldInvalid {
				Field,
			} => InstallError::ContractInstallError::ManifestFieldInvalid(Field),

			_ => InstallError::ContractInstallError::ManifestMissing(String::from(
				"VSIX manifest facts invalid",
			)),
		}
		})?;

	Ok(ManifestFacts::ContractManifestFacts {
		Name:Facts.Name,

		Publisher:Facts.Publisher,

		Version:Facts.Version,
	})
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
		Archive::Read::ReadFullManifest,
		Contract::{InstallError, ManifestFacts},
	},
	dev_log,
};
