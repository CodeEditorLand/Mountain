//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::ZoneInfo: zone snapshot DTO
//!
//! ## Contract
//!
//! - `DTOZoneInfo` serializes and deserializes an authoritative-zone snapshot
//!   with `origin`, `record_count`, `records` and `has_dnssec`.
//! - `MUST` keep those field names as the JSON wire keys (mechanism: `serde`
//!   field names).
//!
//! ## Limits
//!
//! - Does not check that `record_count` matches `records.len()`; the command
//!   owns the values.

/// Authoritative-zone snapshot returned by `dns_get_zone_info`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTOZoneInfo {
	/// Zone origin name, e.g. `editor.land.`.
	pub origin: String,

	/// Number of records in `records`.
	pub record_count: usize,

	/// Zone records in the snapshot.
	pub records: Vec<ZoneRecord>,

	/// Whether the snapshot advertises DNSSEC records.
	pub has_dnssec: bool,
}

use serde::{Deserialize, Serialize};

use crate::Binary::Build::Support::DNSCommands::DTO::ZoneRecord::DTOZoneRecord as ZoneRecord;
