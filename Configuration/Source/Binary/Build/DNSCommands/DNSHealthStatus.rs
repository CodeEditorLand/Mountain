//! # Mountain::Binary::Build::DNSCommands::DNSHealthStatus
//!
//! ## What this is
//!
//! Aggregated DNS health snapshot (server/zone/forward status and most recent
//! error) returned by `dns_get_health_status`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub server_status:String,

	pub zone_status:String,

	pub forward_status:String,

	pub last_error:Option<String>,
}
