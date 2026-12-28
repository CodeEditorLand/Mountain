//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::NotAsUnixTimestamp: ASN1 time to timestamp
//!
//! ## Contract
//!
//! - `NotAsUnixTimestamp(<Asn1Time>) -> Option<i64>`: returns the Unix
//!   timestamp of the parsed X.509 time directly through
//!   `ASN1Time::timestamp()` (UTC seconds since the epoch).
//!
//! ## Limits
//!
//! - Keeps the `Option` return for callers that treat an absent timestamp as
//!   unparseable; a valid `ASN1Time` always yields `Some`.

/// Helper function to convert ASN1Time to Unix timestamp
pub(super) fn Fn(not_after:&x509_parser::time::ASN1Time) -> Option<i64> {

	Some(not_after.timestamp())
}
