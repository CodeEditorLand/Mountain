//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Test::PrivateKeyPEMEncoding: key PEM round-trip
//!
//! ## Contract
//!
//! - `MUST` prove `PrivateKeyDERToPEM` wraps DER in a PRIVATE KEY PEM block and
//!   `PEMToDER` recovers the original bytes.

/// Proves `PrivateKeyDERToPEM` wraps DER in a PRIVATE KEY PEM block and
/// `PEMToDER` recovers the original bytes.
#[test]
fn Fn() {

	let test_data = b"test private key data";

	let pem = CertificateManager::PrivateKeyDERToPEM(test_data).unwrap();

	assert!(
		String::from_utf8_lossy(&pem).contains("-----BEGIN PRIVATE KEY-----")
	);

	assert!(
		String::from_utf8_lossy(&pem).contains("-----END PRIVATE KEY-----")
	);

	assert_eq!(
		CertificateManager::PEMToDER(&pem, "PRIVATE KEY").unwrap(),

		test_data
	);
}

use super::super::CertificateManagerCertificateManager as CertificateManager;
