//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::ForwardAllowList: allowlist DTO
//!
//! ## Contract
//!
//! - `DTOForwardAllowList` serializes and deserializes the allowed external domains under
//!   the `domains` JSON key (mechanism: `serde` field name).
//!
//! ## Limits
//!
//! - Carries data only; the DNS server owns enforcement.

/// The allowed external domains the DNS server may forward queries to,
/// returned by `dns_get_forward_allowlist`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTOForwardAllowList {

	/// Allowed external domains, with trailing dot.
	pub domains:Vec<String>,
}

use serde::{Deserialize, Serialize};
