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

use super::super::Struct;

impl Struct {
	/// Certificate validity period for server certs (1 year)
	pub(crate) const ServerValidityDays:i64 = 365;
}
