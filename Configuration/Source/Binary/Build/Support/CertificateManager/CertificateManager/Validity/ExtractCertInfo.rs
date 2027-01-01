//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::ExtractCertInfo: certificate metadata
//!
//! ## Contract
//!
//! - `ExtractCertInfo(<Der>, <Hostname>, <IsCa>) -> Result<CertificateInfo>`:
//!   parses subject, issuer, validity and SANs from DER; `IsCa` is stored as
//!   `CertificateInfo::is_self_signed`; the SAN extension is optional.
//!
//! ## Limits
//!
//! - Parse failures return `anyhow::Error`; only DNS and IP SANs are kept.

impl CertificateManagerCertificateManager {

	/// Extract certificate information from DER data; `is_ca` is stored as
	/// `CertificateInfo::is_self_signed`.
	pub(crate) fn ExtractCertInfo(
		&self,

		cert_der:&[u8],

		hostname:&str,

		is_ca:bool,
	) -> Result<CertificateInfo> {
		// Parse the X.509 certificate to extract information
		let cert = x509_parser::parse_x509_certificate(cert_der)
			.map_err(|e| anyhow::anyhow!("Failed to parse certificate: {}", e))?
			.1;

		let subject = cert.subject().to_string();

		let issuer = cert.issuer().to_string();

		let valid_from = cert.validity().not_before.to_string();

		let valid_until = cert.validity().not_after.to_string();

		// Extract Subject Alternative Names
		let mut sans = vec![
			hostname.to_string(),

			"127.0.0.1".to_string(),

			"::1".to_string(),
		];

		match cert.extensions().iter().find(|e| {
			e.oid == x509_parser::oid_registry::OID_X509_EXT_SUBJECT_ALT_NAME
		}) {
			Some(ext) => {
				match ext.parsed_extension() {
					ParsedExtension::SubjectAlternativeName(sans_list) => {
						sans = SanNames::Fn(&sans_list.general_names);
					},

					_ => {},
				}
			},

			None => {},
		}

		Ok(CertificateInfo {
			is_self_signed:is_ca,
			issuer,
			sans,
			subject,
			valid_from,
			valid_until,
		})
	}
}

use anyhow::Result;

use x509_parser::extensions::ParsedExtension;

use super::{super::CertificateManagerCertificateManager, SanNames};

use crate::Binary::Build::Support::CertificateManager::CertificateInfo::CertificateManagerCertificateInfo as CertificateInfo;
