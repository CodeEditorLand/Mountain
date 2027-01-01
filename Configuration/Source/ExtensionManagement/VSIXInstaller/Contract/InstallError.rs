//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract::InstallError: InstallError

/// Errors distinct enough that the IPC handler can produce useful messages
/// without a `Error::Common::ErrorCommon` cast. Flattened to String at the
/// handler boundary.
#[derive(Debug, thiserror::Error)]
pub enum ContractInstallError {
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
	ChecksumMismatch { Expected: String, Actual: String },

	/// A VSIX signature is detached: the `.signature.manifest` and
	/// `.signature.p7s` live in a separate `.signature.zip` archive, so a bare
	/// package path cannot be verified on its own.
	#[error(
		"VSIX signature verification requires the detached signature archive for '{0}': the VSIX carries no signature; call VSIXInstaller::Verify::Verify_Signature_Archive::Fn with the .signature.zip path"
	)]
	SignatureArchiveRequired(String),

	/// The signature archive is unreadable, is not a zip, or carries more
	/// entries than a signature archive can legitimately hold.
	#[error("VSIX signature archive is invalid: {0}")]
	SignatureArchiveInvalid(String),

	/// The signature archive has no `.signature.manifest` entry.
	#[error("VSIX signature manifest is missing: {0}")]
	SignatureManifestMissing(String),

	/// The `.signature.manifest` is unreadable or does not match the published
	/// manifest shape (package size/digest, entry map, per-entry digests).
	#[error("VSIX signature manifest is invalid: {0}")]
	SignatureManifestInvalid(String),

	/// The signature archive has no `.signature.p7s` entry.
	#[error("VSIX signature is missing: {0}")]
	SignatureMissing(String),

	/// The `.signature.p7s` CMS structure is malformed, its signed-attribute
	/// digest does not match the manifest, or its signature does not verify
	/// under any embedded X.509 certificate.
	#[error("VSIX signature is invalid: {0}")]
	SignatureInvalid(String),

	/// The signature uses a CMS algorithm or structure this build does not
	/// verify (only one `SignerInfo` with RSA PKCS#1 v1.5 and SHA-256/384/512).
	#[error("VSIX signature uses an unsupported CMS algorithm or shape: {0}")]
	SignatureUnsupported(String),

	/// The manifest's recorded package size or SHA-256 differs from the VSIX
	/// bytes: the package was modified after it was signed.
	#[error("VSIX package integrity check failed: {0}")]
	SignaturePackageMismatch(String),

	/// A manifest-listed entry is absent from the VSIX archive.
	#[error("VSIX signature manifest entry is missing from the package: {0}")]
	SignatureEntryMissing(String),

	/// A manifest-listed entry's size or SHA-256 differs from the manifest.
	#[error("VSIX signature manifest entry is tampered: {0}")]
	SignatureEntryTampered(String),

	/// The VSIX carries a file entry that the signed manifest does not cover.
	#[error(
		"VSIX contains an entry not covered by the signature manifest: {0}"
	)]
	SignatureEntryUnlisted(String),

	/// The CMS signature and every manifest digest verified, but the signer is
	/// not anchored in a trust store this build carries and revocation is not
	/// checked.
	#[error(
		"VSIX signature is cryptographically valid but the signer is untrusted: {0}"
	)]
	SignatureUntrusted(String),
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
