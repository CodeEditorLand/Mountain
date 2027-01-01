//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::CheckCertValidity: validity and renewal
//!
//! ## Contract
//!
//! - `CheckCertValidity(<Pem>) -> Result<CertValidityResult>`: decodes the PEM
//!   certificate, parses `not_after`, and computes `is_valid`,
//!   `days_until_expiry` and `ShouldRenew` (`days <= RenewalThresholdDays`).
//!
//! ## Limits
//!
//! - PEM decode or X.509/time parse failures return `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Check certificate validity and renewal status
	pub(crate) fn CheckCertValidity(
		&self,

		cert_pem:&[u8],
	) -> Result<CertValidityResult> {
		let cert_der = Self::PEMToDER(cert_pem, "CERTIFICATE")?;

		let cert = x509_parser::parse_x509_certificate(&cert_der)
			.map_err(|e| anyhow::anyhow!("Failed to parse certificate: {}", e))?
			.1;

		let not_after_chrono = ParseNotAfter::Fn(&cert.validity().not_after)?;

		let now = chrono::Utc::now();

		let is_valid = now <= not_after_chrono;

		let days_until_expiry = (not_after_chrono - now).num_days();

		let ShouldRenew = days_until_expiry <= Self::RenewalThresholdDays;

		Ok(CertValidityResult {
			ShouldRenew,
			days_until_expiry,
			is_valid,
			not_after:not_after_chrono,
		})
	}
}

use anyhow::Result;

use super::{super::CertificateManagerCertificateManager, ParseNotAfter};

use crate::Binary::Build::Support::CertificateManager::CertValidityResult::CertificateManagerCertValidityResult as CertValidityResult;
