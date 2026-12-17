//! # Mountain::Binary::Build::DNSCommands::ZoneInfo
//!
//! ## What this is
//!
//! Authoritative-zone snapshot returned by `dns_get_zone_info`: `origin`,
//! record list (`ZoneRecord::Struct`), `record_count` and DNSSEC flag.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::Binary::Build::DNSCommands::ZoneRecord::Struct as ZoneRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub origin:String,

	pub record_count:usize,

	pub records:Vec<ZoneRecord>,

	pub has_dnssec:bool,
}
