//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_SHA256: Verify_SHA256

/// Compares the SHA-256 of the file at `Path` with `Expected` (hex,
/// case-insensitive). An empty expected digest is a no-op.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::FilesystemIO` when the file
/// cannot be read and `InstallError::ContractInstallError::ChecksumMismatch`
/// when the digests differ.
pub fn Fn(
	Path: &Path,

	Expected: &str,
) -> Result<(), InstallError::ContractInstallError> {
	let Expected = Expected.trim();

	if Expected.is_empty() {
		return Ok(());
	}

	let (Actual, _) = Hosted::Digest::Stream::Read(Path).map_err(|Error| {
		InstallError::ContractInstallError::FilesystemIO(Error.to_string())
	})?;

	if !Actual.eq_ignore_ascii_case(Expected) {
		return Err(InstallError::ContractInstallError::ChecksumMismatch {
			Expected: Expected.to_string(),
			Actual,
		});
	}

	Ok(())
}

use std::{
	fs::File,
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
