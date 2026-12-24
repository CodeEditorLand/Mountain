//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::SignatureVerificationIsExplicitlyUnsupported: SignatureVerificationIsExplicitlyUnsupported

use crate::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature;
use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;


	/// Signature verification is an explicit unsupported exit for an existing
	/// VSIX and a missing-source error otherwise.
	#[test]
	fn signature_verification_is_explicitly_unsupported() {
		let Existing = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

		assert!(matches!(
			Verify_Signature::Fn(Existing),
			Err(InstallError::Enum::SignatureUnsupported(_))
		));

		let Missing = Existing.join("land-test-missing.vsix");

		assert!(matches!(
			Verify_Signature::Fn(&Missing),
			Err(InstallError::Enum::SourceMissing(_))
		));
	}
