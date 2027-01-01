//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::DNSServerInfo: server information DTO
//!
//! ## Contract
//!
//! - `DTODNSServerInfo` serializes and deserializes as basic server information
//!   with `port`, `is_running` and `startup_time`.
//! - `MUST` keep those field names as the JSON wire keys (mechanism: `serde`
//!   field names).
//!
//! ## Limits
//!
//! - Does not check that `port` and `is_running` agree; the command owns the
//!   values.

/// Basic DNS server information returned to the webview by
/// `dns_get_server_info`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DTODNSServerInfo {
	/// DNS server UDP port; `0` means not running.
	pub port: u16,

	/// Whether the DNS server is running (`port > 0`).
	pub is_running: bool,

	/// Recorded server bind instant, or `unknown`.
	pub startup_time: String,
}

use serde::{Deserialize, Serialize};
