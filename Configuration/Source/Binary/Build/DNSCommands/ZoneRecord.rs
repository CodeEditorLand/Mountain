//! # Mountain::Binary::Build::DNSCommands::ZoneRecord
//!
//! ## What this is
//!
//! Single DNS zone record (`name` / `record_type` / `ttl` / `data`) returned
//! inside `ZoneInfo::Struct`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub record_type:String,

	pub ttl:u32,

	pub data:String,
}
