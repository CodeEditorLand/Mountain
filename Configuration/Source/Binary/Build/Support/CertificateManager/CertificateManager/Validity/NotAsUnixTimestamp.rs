//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::NotAsUnixTimestamp: ASN1 time to timestamp
//!
//! ## Contract
//!
//! - `NotAsUnixTimestamp(<Asn1Time>) -> Option<i64>`: parses the X.509 time
//!   string in `%Y%m%d%H%M%SZ` or `%Y%m%d%H%M%S` form (or zero-padded) and
//!   returns its Unix timestamp, or `None` when unparseable.
//!
//! ## Limits
//!
//! - Compatibility fallback for x509_parser versions; no timezone conversion.

use super::super::Struct;

impl Struct {
	/// Helper function to convert ASN1Time to Unix timestamp
	pub(super) fn NotAsUnixTimestamp(
		not_after:&x509_parser::time::ASN1Time,
	) -> Option<i64> {
		// Try to use the to_unix() method if available
		// This is a compatibility layer for different x509_parser versions
		let time_str = not_after.to_string();

		// Parse manually for now as fallback
		// Format is typically YYYYMMDDHHMMSSZ or similar
		let dt =
			chrono::NaiveDateTime::parse_from_str(&time_str, "%Y%m%d%H%M%SZ")
				.or_else(|_| {
					chrono::NaiveDateTime::parse_from_str(
						&time_str,
						"%Y%m%d%H%M%S",
					)
				})
				.or_else(|_| {
					chrono::NaiveDateTime::parse_from_str(
						&format!("{}000000", time_str),
						"%Y%m%d%H%M%S",
					)
				})
				.ok()?;

		Some(dt.and_utc().timestamp())
	}
}
