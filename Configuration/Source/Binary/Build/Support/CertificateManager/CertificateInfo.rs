//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateInfo: certificate metadata
//!
//! ## Contract
//!
//! - `CertificateManagerCertificateInfo`: serialisable certificate metadata
//!   with `subject`, `issuer`, `valid_from`, `valid_until`, `is_self_signed`
//!   and `sans`.
//!
//! ## Limits
//!
//! - Carries rendered strings only; no parsing or validation.

/// Certificate information for display and validation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CertificateManagerCertificateInfo {
	/// Certificate subject as rendered from the X.509 certificate
	pub subject: String,

	/// Certificate issuer as rendered from the X.509 certificate
	pub issuer: String,

	/// Validity start time as rendered from the X.509 certificate
	pub valid_from: String,

	/// Validity end time as rendered from the X.509 certificate
	pub valid_until: String,

	/// Whether this is a self-signed certificate
	pub is_self_signed: bool,

	/// Subject Alternative Names
	pub sans: Vec<String>,
}
