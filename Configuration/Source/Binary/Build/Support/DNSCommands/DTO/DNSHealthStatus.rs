//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::DNSHealthStatus: DNS health snapshot
//!
//! ## Contract
//!
//! - `DTODNSHealthStatus` serializes and deserializes as a DNS health snapshot
//!   with `server_status`, `zone_status`, `forward_status` and `last_error`.
//! - `MUST` keep those field names as the JSON wire keys (mechanism: `serde`
//!   field names).
//!
//! ## Limits
//!
//! - Does not validate the status strings or derive health from them; the
//!   command owns the values.

/// Aggregated DNS health snapshot returned by `dns_get_health_status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTODNSHealthStatus {
	/// Server status string, e.g. `running` or `stopped`.
	pub server_status: String,

	/// Zone status string, e.g. `active` or `inactive`.
	pub zone_status: String,

	/// Forwarder status string, e.g. `active` or `inactive`.
	pub forward_status: String,

	/// Most recent error message, if any.
	pub last_error: Option<String>,
}

use serde::{Deserialize, Serialize};
