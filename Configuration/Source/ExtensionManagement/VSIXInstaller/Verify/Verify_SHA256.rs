//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_SHA256: Verify_SHA256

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

/// Compares the SHA-256 of the file at `Path` with `Expected` (hex,
/// case-insensitive). An empty expected digest is a no-op.
///
/// # Errors
///
/// Returns `InstallError::Enum::FilesystemIO` when the file cannot be read and
/// `InstallError::Enum::ChecksumMismatch` when the digests differ.
pub fn Fn(Path:&Path, Expected:&str) -> Result<(), InstallError::Enum> {
	let Expected = Expected.trim();

	if Expected.is_empty() {
		return Ok(());
	}

	let Bytes = fs::read(Path)
		.map_err(|Error| InstallError::Enum::FilesystemIO(Error.to_string()))?;

	let Actual = hex::encode(Sha256::digest(&Bytes));

	if !Actual.eq_ignore_ascii_case(Expected) {
		return Err(InstallError::Enum::ChecksumMismatch {
			Expected:Expected.to_string(),
			Actual,
		});
	}

	Ok(())
}
