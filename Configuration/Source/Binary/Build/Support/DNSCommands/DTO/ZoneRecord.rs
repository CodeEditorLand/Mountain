//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::ZoneRecord: single zone record DTO
//!
//! ## Contract
//!
//! - `DTOZoneRecord` serializes and deserializes one DNS zone record with
//!   `name`, `record_type`, `ttl` and `data`.
//! - `MUST` keep those field names as the JSON wire keys (mechanism: `serde`
//!   field names).
//!
//! ## Limits
//!
//! - Does not validate the record type or payload format; callers supply the
//!   values.

/// Single DNS zone record returned inside `ZoneInfo::DTOZoneInfo`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTOZoneRecord {
	/// Record owner name, e.g. `editor.land.`.
	pub name: String,

	/// DNS record type, e.g. `A` or `SOA`.
	pub record_type: String,

	/// Record time-to-live in seconds.
	pub ttl: u32,

	/// Record payload text.
	pub data: String,
}

use serde::{Deserialize, Serialize};
