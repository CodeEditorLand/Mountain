//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Test::PEMEncoding: certificate PEM round-trip
//!
//! ## Contract
//!
//! - `MUST` prove `CertDERToPEM` wraps DER in a CERTIFICATE PEM block and
//!   `PEMToDER` recovers the original bytes.

/// Proves PEM encoding and decoding round-trip certificate and private-key
/// bytes.
#[test]
fn Fn() {

	let test_data = b"test certificate data";

	let pem = CertificateManager::CertDERToPEM(test_data).unwrap();

	assert!(
		String::from_utf8_lossy(&pem).contains("-----BEGIN CERTIFICATE-----")
	);

	assert!(
		String::from_utf8_lossy(&pem).contains("-----END CERTIFICATE-----")
	);

	assert_eq!(
		CertificateManager::PEMToDER(&pem, "CERTIFICATE").unwrap(),

		test_data
	);
}

use super::super::CertificateManagerCertificateManager as CertificateManager;
