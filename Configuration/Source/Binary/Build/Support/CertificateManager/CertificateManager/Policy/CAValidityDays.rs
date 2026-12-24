//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Policy::CAValidityDays: CA lifetime
//!
//! ## Contract
//!
//! - `CAValidityDays::Const`: CA validity period in days (10 years).
//!
//! ## Limits
//!
//! - Constant only.

use super::super::Struct;

impl Struct {
	/// Certificate validity period for CA (10 years)
	pub(crate) const CAValidityDays:i64 = 365 * 10;
}
