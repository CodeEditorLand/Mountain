//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertValidityResult: validity check result
//!
//! ## Contract
//!
//! - `CertificateManagerCertValidityResult`: validity check result with
//!   `is_valid`, `days_until_expiry`, `ShouldRenew` and `not_after`.
//!
//! ## Limits
//!
//! - Computed from X.509 `not_after` only; no revocation check.

/// Certificate validity check result
#[derive(Debug, Clone)]
pub(crate) struct CertificateManagerCertValidityResult {
	/// Whether the certificate is currently valid
	pub(crate) is_valid: bool,

	/// Days until expiry (negative if expired)
	pub(crate) days_until_expiry: i64,

	/// Whether renewal is recommended
	pub(crate) ShouldRenew: bool,

	/// Certificate expiry time
	pub(crate) not_after: DateTime<Utc>,
}

use chrono::{DateTime, Utc};
