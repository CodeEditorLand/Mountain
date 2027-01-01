//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::DNSResolutionResult: resolution result
//!
//! ## Contract
//!
//! - `DTODNSResolutionResult` serializes and deserializes as a resolution
//!   result with `domain`, `record_type`, `addresses`, `ttl`, `succeeded` and
//!   `error`.
//! - `MUST` keep those field names as the JSON wire keys (mechanism: `serde`
//!   field names).
//!
//! ## Limits
//!
//! - Does not validate addresses, TTL or the `succeeded`/`error` relationship;
//!   the command owns the values.

/// Result envelope from a manual DNS resolution test (`dns_resolve`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTODNSResolutionResult {
	/// Queried domain name.
	pub domain: String,

	/// DNS record type queried, e.g. `A`.
	pub record_type: String,

	/// Resolved address strings.
	pub addresses: Vec<String>,

	/// Record time-to-live in seconds; `0` when unresolved.
	pub ttl: u32,

	/// Whether resolution succeeded.
	pub succeeded: bool,

	/// Error message when resolution did not succeed.
	pub error: Option<String>,
}

use serde::{Deserialize, Serialize};
