//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract::ManifestFacts: ManifestFacts

/// Manifest facts we need before we start writing files.
pub(in crate::ExtensionManagement::VSIXInstaller) struct ContractManifestFacts {
	/// Publisher name from the manifest.
	pub(in crate::ExtensionManagement::VSIXInstaller) Publisher: String,

	/// Extension name from the manifest.
	pub(in crate::ExtensionManagement::VSIXInstaller) Name: String,

	/// Version string from the manifest.
	pub(in crate::ExtensionManagement::VSIXInstaller) Version: String,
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
	dev_log,
};
