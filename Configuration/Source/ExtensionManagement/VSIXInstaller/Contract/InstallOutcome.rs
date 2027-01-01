//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract::InstallOutcome: InstallOutcome

/// Everything an IPC handler needs after a successful install.
#[derive(Debug)]
pub struct ContractInstallOutcome {
	/// `<publisher>.<name>` - the canonical identifier string.
	pub Identifier: String,

	/// Semver string from the manifest.
	pub Version: String,

	/// Extracted target directory on disk.
	pub InstalledAt: PathBuf,

	/// Fully-populated DTO, ready to `AddOrUpdate` in ScannedExtensions.
	pub Description: ExtensionDescriptionStateDTO,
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
