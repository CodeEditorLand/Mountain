//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Encoding::CertDERToPEM: DER certificate to PEM
//!
//! ## Contract
//!
//! - `CertDERToPEM(<Der>) -> Result<Vec<u8>>`: wraps DER bytes in a
//!   `CERTIFICATE` PEM block.
//!
//! ## Limits
//!
//! - Encoding cannot fail in practice; the `Result` is preserved.

impl CertificateManagerCertificateManager {

	/// Convert DER certificate to PEM format
	pub(crate) fn CertDERToPEM(der:&[u8]) -> Result<Vec<u8>> {
		let pem = pem::Pem::new("CERTIFICATE".to_string(), der.to_vec());

		let pem_str = pem::encode(&pem);

		Ok(pem_str.into_bytes())
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;
