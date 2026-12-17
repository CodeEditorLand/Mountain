//! # Mountain::Binary::Build::DNSCommands::DNSServerInfo
//!
//! ## What this is
//!
//! Basic DNS server information returned to the webview by
//! `dns_get_server_info`: `port`, `is_running` and `startup_time`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub port:u16,

	pub is_running:bool,

	pub startup_time:String,
}
