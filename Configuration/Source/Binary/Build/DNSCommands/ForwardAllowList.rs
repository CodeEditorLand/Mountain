//! # Mountain::Binary::Build::DNSCommands::ForwardAllowList
//!
//! ## What this is
//!
//! The allowed external domains the DNS server may forward queries to,
//! returned by `dns_get_forward_allowlist`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the DNS server
//!   owns enforcement.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub domains:Vec<String>,
}
