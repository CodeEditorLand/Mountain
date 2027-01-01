//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Lifecycle::GenerateCACert: generate the CA
//!
//! ## Contract
//!
//! - `GenerateCACert() -> Result<(cert_pem, key_pem)>`: generates a self-signed
//!   ECDSA P-256 CA with `CA:TRUE`, DigitalSignature/keyCertSign/CRLSign usages
//!   and validity `CAValidityDays`.
//!
//! ## Limits
//!
//! - Key generation or signing failures propagate as `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Generate a new self-signed CA certificate
	///
	/// Returns (certificate PEM, private key PEM) tuple.
	///
	/// The CA certificate:
	/// - Uses the rcgen default key algorithm (ECDSA P-256)
	/// - Has CA:TRUE basic constraint
	/// - Allows DigitalSignature, keyCertSign and CRLSign key usage
	/// - Is valid for 10 years
	pub(super) fn GenerateCACert(&self) -> Result<(Vec<u8>, Vec<u8>)> {
		dev_log!("security", "generating new CA certificate");

		// Generate a basic key pair
		let key_pair = rcgen::KeyPair::generate()?;

		// Build certificate using rcgen API
		let mut params = rcgen::CertificateParams::default();

		params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);

		params.distinguished_name = rcgen::DistinguishedName::new();

		// Set validity period using current date
		let now = chrono::Utc::now();

		params.not_before = rcgen::date_time_ymd(
			now.format("%Y").to_string().parse::<i32>().unwrap_or(2024),

			now.format("%m").to_string().parse::<u8>().unwrap_or(1),

			now.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		let expiry = now + chrono::Duration::days(Self::CAValidityDays as i64);

		params.not_after = rcgen::date_time_ymd(
			expiry.format("%Y").to_string().parse::<i32>().unwrap_or(2025),

			expiry.format("%m").to_string().parse::<u8>().unwrap_or(1),

			expiry.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		params.key_usages = vec![
			rcgen::KeyUsagePurpose::DigitalSignature,

			rcgen::KeyUsagePurpose::KeyCertSign,

			rcgen::KeyUsagePurpose::CrlSign,
		];

		// Using CertificateParams directly with KeyPair (correct API for rcgen
		// 0.14.x)
		let cert = params.self_signed(&key_pair)?;

		// We want PEM format for the certificate manager
		let cert_pem = cert.pem();

		let key_pem = key_pair.serialize_pem();

		dev_log!("security", "CA certificate generated successfully");

		Ok((cert_pem.into_bytes(), key_pem.into_bytes()))
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;

use crate::dev_log;
