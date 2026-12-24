//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Policy::RenewalThresholdDays: renewal window
//!
//! ## Contract
//!
//! - `RenewalThresholdDays::Const`: renewal threshold in days (30).
//!
//! ## Limits
//!
//! - Constant only.

use super::super::Struct;

impl Struct {
	/// Renewal threshold (renew if expiring within 30 days)
	pub const RenewalThresholdDays:i64 = 30;
}
