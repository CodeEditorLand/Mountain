//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature: Verify_Signature

/// Explicit unsupported exit for VSIX CMS/PKCS#7 signature verification.
///
/// # Errors
///
/// Returns `InstallError::Enum::SourceMissing` when the VSIX path does not exist and
/// `InstallError::Enum::SignatureUnsupported` otherwise: this crate carries no
/// CMS/PKCS#7 verifier, so a caller that requires a verified signature is
/// refused by name rather than given a silent pass.
pub fn Fn(Path:&Path) -> Result<(), InstallError::Enum> {
	if !Path.exists() {
		return Err(InstallError::Enum::SourceMissing(Path.to_path_buf()));
	}

	Err(InstallError::Enum::SignatureUnsupported(Path.display().to_string()))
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

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
