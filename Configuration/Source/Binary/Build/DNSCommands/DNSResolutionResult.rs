//! # Mountain::Binary::Build::DNSCommands::DNSResolutionResult
//!
//! ## What this is
//!
//! Result envelope from a manual DNS resolution test (`dns_resolve`): domain,
//! record type, resolved addresses, TTL, success flag and optional error.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub domain:String,

	pub record_type:String,

	pub addresses:Vec<String>,

	pub ttl:u32,

	pub succeeded:bool,

	pub error:Option<String>,
}
