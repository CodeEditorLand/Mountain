//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Status: health status command
//!
//! ## Contract
//!
//! - `dns_get_health_status(<DNSPort>) -> Result<DNSHealthStatus, String>`:
//!   when `dns_port.0 == 0` returns `server_status: "stopped"`, `zone_status:
//!   "inactive"`, `forward_status: "inactive"` and `last_error: Some("DNS
//!   server is not running")`; otherwise returns `"running"`, `"active"`,
//!   `"active"` and `None`.
//!
//! ## Limits
//!
//! - Always returns `Ok`; the `Result` is the Tauri command signature.
//! - Static snapshot keyed only on `dns_port`; it does not probe the DNS server
//!   or zone.

/// Returns the aggregated DNS health snapshot for the current port.
///
/// # Errors
///
/// Never returns `Err`; the `Result` is the Tauri command signature.
#[tauri::command]
pub fn dns_get_health_status(
	dns_port: State<DNSPort>,
) -> Result<DNSHealthStatus, String> {
	if dns_port.0 == 0 {
		return Ok(DNSHealthStatus {
			forward_status: "inactive".to_string(),
			last_error: Some("DNS server is not running".to_string()),
			server_status: "stopped".to_string(),
			zone_status: "inactive".to_string(),
		});
	}

	Ok(DNSHealthStatus {
		forward_status: "active".to_string(),
		last_error: None,
		server_status: "running".to_string(),
		zone_status: "active".to_string(),
	})
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::DTO::DNSHealthStatus::DTODNSHealthStatus as DNSHealthStatus,
};
