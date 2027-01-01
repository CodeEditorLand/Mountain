//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature: Verify_Signature

/// Single-path signature check for a VSIX file.
///
/// A VSIX signature is detached: `.signature.manifest` and `.signature.p7s`
/// live in a separate `.signature.zip` archive, never inside the VSIX bytes
/// the manifest hashes. A single path therefore cannot verify a signature.
/// Callers that hold the signature archive use
/// `Verify_Signature_Archive::Fn(<VSIXPath>, <SignatureArchivePath>)`;
/// callers that need the signer to be trusted use
/// `Verify_Signature_Archive::Require_Trusted::Fn`.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::SourceMissing` when the path
/// does not exist
/// and `InstallError::ContractInstallError::SignatureArchiveRequired` for any
/// existing path: the caller must supply the detached signature archive.
pub fn Fn(Path: &Path) -> Result<(), InstallError::ContractInstallError> {
	if !Path.exists() {
		return Err(InstallError::ContractInstallError::SourceMissing(
			Path.to_path_buf(),
		));
	}

	Err(InstallError::ContractInstallError::SignatureArchiveRequired(
		Path.display().to_string(),
	))
}

use std::path::Path;

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
