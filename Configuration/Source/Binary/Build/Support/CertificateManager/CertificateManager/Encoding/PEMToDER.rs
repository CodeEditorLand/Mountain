//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Encoding::PEMToDER: PEM to DER
//!
//! ## Contract
//!
//! - `PEMToDER(<Pem>, <Label>) -> Result<Vec<u8>>`: parses a PEM block and
//!   returns its DER contents when the tag equals `Label`; non-UTF-8 input,
//!   parse failures and label mismatches return `anyhow::Error`.
//!
//! ## Limits
//!
//! - Single PEM block only.

impl CertificateManagerCertificateManager {

	/// Convert PEM to DER
	pub(crate) fn PEMToDER(pem:&[u8], label:&str) -> Result<Vec<u8>> {
		let pem_str = String::from_utf8(pem.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid PEM UTF-8: {}", e))?;

		let pem = pem::parse(&pem_str)
			.map_err(|e| anyhow::anyhow!("Failed to parse PEM: {}", e))?;

		if pem.tag() != label {
			return Err(anyhow::anyhow!(
				"Expected PEM label '{}', found '{}'",

				label,

				pem.tag()
			));
		}

		Ok(pem.contents().to_vec())
	}
}

use anyhow::Result;

use super::super::CertificateManagerCertificateManager;
