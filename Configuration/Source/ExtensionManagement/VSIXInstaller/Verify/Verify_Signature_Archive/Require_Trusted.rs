//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive::Require_Trusted: Require_Trusted

/// Strict signature check: returns the report only when the signer is anchored
/// in a trust store.
///
/// This build carries no trust anchors, so `Trust::IntegrityOnlyUntrusted`
/// is converted into `InstallError::Enum::SignatureUntrusted` naming the
/// signer subject. Use this entry point when "verified" must mean "trusted
/// publisher", and `Verify_Signature_Archive::Fn` when an integrity report is
/// enough for the caller to inspect.
///
/// # Errors
///
/// Same errors as `Verify_Signature_Archive::Fn`, plus
/// `InstallError::Enum::SignatureUntrusted` whenever the integrity checks pass
/// but the signer cannot be anchored in a trust store.
pub fn Fn(
	VSIXPath:&Path,

	SignatureArchivePath:&Path,
) -> Result<SignatureReport::Struct, InstallError::Enum> {
	let Report = Verify_Signature_Archive::Fn(VSIXPath, SignatureArchivePath)?;

	match Report.Trust {
		SignatureReport::Trust::IntegrityOnlyUntrusted => {
			Err(InstallError::Enum::SignatureUntrusted(format!(
				"{}: signature integrity verified (signer subject '{}'), but no trust anchor, certificate-chain or revocation policy is available in this build",
				VSIXPath.display(),
				Report.SignerSubject
			)))
		},
	}
}

use std::path::Path;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::{InstallError, SignatureReport},
	Verify::Verify_Signature_Archive,
};
