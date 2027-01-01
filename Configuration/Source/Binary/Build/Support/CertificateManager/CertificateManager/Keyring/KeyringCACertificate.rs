//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Keyring::KeyringCACertificate: CA cert entry
//!
//! ## Contract
//!
//! - `KeyringCACertificate::Const`: keyring entry suffix for the CA certificate
//!   (`ca_certificate`).
//!
//! ## Limits
//!
//! - Constant only.

impl CertificateManagerCertificateManager {

	/// Keyring entry name for CA certificate
	pub(crate) const KeyringCACertificate:&'static str = "ca_certificate";
}

use super::super::CertificateManagerCertificateManager;
