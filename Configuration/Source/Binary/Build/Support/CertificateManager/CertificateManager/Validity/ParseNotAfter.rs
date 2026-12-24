//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity::ParseNotAfter: parse not_after
//!
//! ## Contract
//!
//! - `ParseNotAfter(<Asn1Time>) -> Result<DateTime<Utc>>`: converts X.509
//!   `not_after` to a UTC chrono timestamp via `NotAsUnixTimestamp`.
//!
//! ## Limits
//!
//! - Unparseable times return `anyhow::Error`.

use anyhow::Result;
use chrono::{DateTime, Utc};

use super::super::Struct;
use super::NotAsUnixTimestamp;

impl Struct {
	/// Parse X.509 not_after time to chrono DateTime
	pub(super) fn ParseNotAfter(
		not_after:&x509_parser::time::ASN1Time,
	) -> Result<DateTime<Utc>> {
		// Convert from string representation using x509_parser ASN1Time

		DateTime::from_timestamp(
			NotAsUnixTimestamp::Fn(not_after).ok_or_else(|| {
				anyhow::anyhow!("Failed to convert not_after to timestamp")
			})?,
			0,
		)
		.ok_or_else(|| anyhow::anyhow!("Invalid timestamp"))
		.map(|dt| dt.to_utc())
	}
}
