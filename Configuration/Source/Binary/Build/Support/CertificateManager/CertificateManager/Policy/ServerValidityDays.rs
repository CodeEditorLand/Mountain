//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Policy::ServerValidityDays: server lifetime
//!
//! ## Contract
//!
//! - `ServerValidityDays::Const`: server certificate validity period in days (1
//!   year).
//!
//! ## Limits
//!
//! - Constant only.

impl CertificateManagerCertificateManager {

	/// Certificate validity period for server certs (1 year)
	pub(crate) const ServerValidityDays:i64 = 365;
}

use super::super::CertificateManagerCertificateManager;
