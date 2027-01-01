//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::SanNames: SAN rendering
//!
//! ## Contract
//!
//! - `SanNames(<GeneralNames>) -> Vec<String>`: renders DNS names as text and
//!   IP addresses through `AddressText`; other SAN variants are dropped.
//!
//! ## Limits
//!
//! - Closed union of DNS and IP address families.

/// The text form of the DNS and IP subject alternative names a certificate
/// carries; other SAN variants are dropped.
///
/// The certificate's SAN extension is optional and its entries are a closed
/// union of address families; both facts are decided here rather than in the
/// method that reads the certificate, so the extraction site stays one call.
pub(super) fn Fn(
	Names:&[x509_parser::extensions::GeneralName<'_>],
) -> Vec<String> {

	Names
		.iter()
		.filter_map(|Each| {
			match Each {
				x509_parser::extensions::GeneralName::DNSName(DNS) => {
					Some(DNS.to_string())
				},

				x509_parser::extensions::GeneralName::IPAddress(Address) => {
					Some(AddressText::Fn(Address.as_ref()))
				},

				_ => None,
			}
		})
		.collect()
}

use super::AddressText;
