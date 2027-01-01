//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Keyring::KeyringCAKey: CA key entry
//!
//! ## Contract
//!
//! - `KeyringCAKey::Const`: keyring entry suffix for the CA private key
//!   (`ca_private_key`).
//!
//! ## Limits
//!
//! - Constant only.

impl CertificateManagerCertificateManager {

	/// Keyring entry name for CA private key
	pub(crate) const KeyringCAKey:&'static str = "ca_private_key";
}

use super::super::CertificateManagerCertificateManager;
