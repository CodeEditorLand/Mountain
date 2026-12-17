//! # Mountain::Binary::Build::DNSCommands::Health
//!
//! ## What this is
//!
//! `dns_health_check` Tauri command: thin wrapper over `dns_get_health_status`
//! flattening to a `bool` (server running, zone and forward active, no last
//! error) for automated monitoring.
//!
//! ## What it refuses
//!
//! - Any unhealthy component or recorded last error: returns `false`.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::Status::dns_get_health_status,
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_health_check(dns_port:State<DNSPort>) -> Result<bool, String> {
	let health = dns_get_health_status(dns_port)?;

	Ok(health.server_status == "running"
		&& health.zone_status == "active"
		&& health.forward_status == "active"
		&& health.last_error.is_none())
}
