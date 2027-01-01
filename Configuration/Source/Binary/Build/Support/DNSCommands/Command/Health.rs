//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Health: boolean DNS health command
//!
//! ## Contract
//!
//! - `dns_health_check(<DNSPort>) -> Result<bool, String>`: calls
//!   `dns_get_health_status` and returns `true` only when the server is
//!   `running`, zone and forward statuses are `active`, and `last_error` is
//!   `None`; propagates the inner `Err`.
//! - Refuses any unhealthy component or recorded error by returning `false`
//!   (mechanism: boolean conjunction).
//!
//! ## Limits
//!
//! - Reports the snapshot's string fields only; it does not probe DNS
//!   resolution.

/// Returns whether every DNS health component is healthy.
///
/// # Errors
///
/// Propagates any error from `dns_get_health_status`.
#[tauri::command]
pub fn dns_health_check(dns_port: State<DNSPort>) -> Result<bool, String> {
	let health = dns_get_health_status(dns_port)?;

	Ok(health.server_status == "running"
		&& health.zone_status == "active"
		&& health.forward_status == "active"
		&& health.last_error.is_none())
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::Command::Status::dns_get_health_status,
};
