//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::AddressText: IP SAN text
//!
//! ## Contract
//!
//! - `AddressText(<Octets>) -> String`: dotted quad for 4 octets,
//!   colon-separated leading octets for 16, or `?` otherwise.
//!
//! ## Limits
//!
//! - 16-octet form renders only the first five octets.

/// Render one address SAN as text: a dotted quad for 4 octets, colon-separated
/// leading octets for 16, or `?` otherwise.
pub(super) fn Fn(Octets:&[u8]) -> String {

	match Octets.len() {
		4 => format!("{}.{}.{}.{}", Octets[0], Octets[1], Octets[2], Octets[3]),

		16 => {
			format!(
				"::{}:{}:{}:{}:{}",

				Octets[0], Octets[1], Octets[2], Octets[3], Octets[4]
			)
		},

		_ => "?".to_string(),
	}
}
