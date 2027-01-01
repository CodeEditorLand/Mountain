//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::ShouldRenew: renewal predicate
//!
//! ## Contract
//!
//! - `ShouldRenew(<CertPEM>) -> bool`: true when the certificate expires within
//!   `RenewalThresholdDays` or its validity cannot be parsed.
//!
//! ## Limits
//!
//! - Unparseable validity forces renewal.

impl CertificateManagerCertificateManager {

	/// Check if a certificate should be renewed
	///
	/// Returns true if the certificate is expiring within
	/// `RenewalThresholdDays`, or if its validity cannot be parsed.
	pub fn ShouldRenew(&self, cert_pem:&[u8]) -> bool {
		match self.CheckCertValidity(cert_pem) {
			Ok(result) => result.ShouldRenew,

			Err(_) => {
				// If we can't parse validity, err on the side of renewal
				dev_log!(
					"security",

					"warn: could not parse certificate validity, forcing \
					 renewal"
				);

				true
			},
		}
	}
}

use super::super::CertificateManagerCertificateManager;

use crate::dev_log;
