//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::SignatureVerificationRequiresArchive: SignatureVerificationRequiresArchive

/// A bare VSIX path cannot verify a detached signature: an existing path is
/// refused with `SignatureArchiveRequired` (not a silent pass and not a
/// blanket "unsupported"), and a missing path is still a missing source.
#[test]
fn signature_verification_requires_detached_archive() {

	let Existing = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	assert!(matches!(
		Verify_Signature::Fn(Existing),

		Err(InstallError::ContractInstallError::SignatureArchiveRequired(_))
	));

	assert!(matches!(
		Verify_Signature::Fn(&Existing.join("land-test-missing.vsix")),

		Err(InstallError::ContractInstallError::SourceMissing(_))
	));
}

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::InstallError,
	Verify::Verify_Signature,
};
