//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Encoding::PrivateKeyDERToPEM: DER key to PEM
//!
//! ## Contract
//!
//! - `PrivateKeyDERToPEM(<Der>) -> Result<Vec<u8>>`: wraps DER bytes in a
//!   `PRIVATE KEY` PEM block.
//!
//! ## Limits
//!
//! - Encoding cannot fail in practice; the `Result` is preserved.

impl CertificateManagerCertificateManager {

	/// Convert DER private key to PEM format
	pub(crate) fn PrivateKeyDERToPEM(der:&[u8]) -> Result<Vec<u8>> {
		let pem = pem::Pem::new("PRIVATE KEY".to_string(), der.to_vec());

		let pem_str = pem::encode(&pem);

		Ok(pem_str.into_bytes())
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;
