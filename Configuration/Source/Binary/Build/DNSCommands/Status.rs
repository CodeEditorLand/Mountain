//! # Mountain::Binary::Build::DNSCommands::Status
//!
//! ## What this is
//!
//! `dns_get_health_status` Tauri command: aggregated server/zone/forward
//! status snapshot.
//!
//! ## What it refuses
//!
//! - A stopped server (`dns_port == 0`): reports `stopped`/`inactive` with
//!   `last_error: "DNS server is not running"`.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::DNSHealthStatus::Struct as DNSHealthStatus,
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_get_health_status(
	dns_port:State<DNSPort>,
) -> Result<DNSHealthStatus, String> {
	if dns_port.0 == 0 {
		return Ok(DNSHealthStatus {
			server_status:"stopped".to_string(),
			zone_status:"inactive".to_string(),
			forward_status:"inactive".to_string(),
			last_error:Some("DNS server is not running".to_string()),
		});
	}

	Ok(DNSHealthStatus {
		server_status:"running".to_string(),
		zone_status:"active".to_string(),
		forward_status:"active".to_string(),
		last_error:None,
	})
}
