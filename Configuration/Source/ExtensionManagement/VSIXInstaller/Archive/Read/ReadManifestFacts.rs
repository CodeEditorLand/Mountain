//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Read::ReadManifestFacts: ReadManifestFacts

/// Reads publisher, name and version from the archive manifest.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(VSIXPath:&Path) -> Result<ManifestFacts::Struct, InstallError::Enum> {
	let Manifest = ReadFullManifest::Fn(VSIXPath)?;

	let Publisher = ReadStringField::Fn(&Manifest, "publisher")?;

	let Name = ReadStringField::Fn(&Manifest, "name")?;

	let Version = ReadStringField::Fn(&Manifest, "version")?;

	Validate_Field::Fn("publisher", &Publisher)?;

	Validate_Field::Fn("name", &Name)?;

	Validate_Field::Fn("version", &Version)?;

	Ok(ManifestFacts::Struct { Name, Publisher, Version })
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

use crate::ExtensionManagement::VSIXInstaller::Archive::Extract::Validate_Field;
use crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest;
use crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadStringField;
use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
use crate::ExtensionManagement::VSIXInstaller::Contract::ManifestFacts;
