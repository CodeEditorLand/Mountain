//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Policy::CAValidityDays: CA lifetime
//!
//! ## Contract
//!
//! - `CAValidityDays::Const`: CA validity period in days (10 years).
//!
//! ## Limits
//!
//! - Constant only.

impl CertificateManagerCertificateManager {

	/// Certificate validity period for CA (10 years)
	pub(crate) const CAValidityDays:i64 = 365 * 10;
}

use super::super::CertificateManagerCertificateManager;
