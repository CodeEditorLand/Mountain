//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract::InstallError: InstallError

/// Errors distinct enough that the IPC handler can produce useful messages
/// without a `Error::Common::Enum` cast. Flattened to String at the handler
/// boundary.
#[derive(Debug, thiserror::Error)]
pub enum Enum {

	/// The VSIX path does not exist.
	#[error("VSIX path '{0}' does not exist")]
	SourceMissing(PathBuf),

	/// The archive could not be opened or read.
	#[error("VSIX archive read failure: {0}")]
	ArchiveRead(String),

	/// `extension/package.json` is missing or unreadable.
	#[error("VSIX manifest missing or unreadable: {0}")]
	ManifestMissing(String),

	/// A required manifest field is missing or empty.
	#[error("VSIX manifest missing required field '{0}'")]
	ManifestFieldMissing(&'static str),

	/// A manifest field contains an empty, dot-only, separator-bearing or
	/// reserved value that must not become part of the install path.
	#[error("VSIX manifest field '{0}' is invalid")]
	ManifestFieldInvalid(&'static str),

	/// Filesystem operation failed during install.
	#[error("Filesystem error during install: {0}")]
	FilesystemIO(String),

	/// The VSIX file's SHA-256 does not match the expected digest.
	#[error("VSIX checksum mismatch: expected {Expected}, got {Actual}")]
	ChecksumMismatch { Expected:String, Actual:String },

	/// The caller required a VSIX CMS/PKCS#7 signature verification, which this
	/// build cannot perform.
	#[error(
		"VSIX signature verification is unsupported for '{0}': no CMS/PKCS#7 verifier is available"
	)]
	SignatureUnsupported(String),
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
