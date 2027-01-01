//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Server: server info command
//!
//! ## Contract
//!
//! - `dns_get_server_info(<DNSPort>) -> Result<DNSServerInfo, String>`: returns
//!   `port`, `is_running = port > 0` and `startup_time` from
//!   `StartupTime::Get::Fn`.
//!
//! ## Limits
//!
//! - Always returns `Ok`; the `Result` is the Tauri command signature.
//! - Reports `port == 0` as not running instead of an error and does not probe
//!   the socket.

/// Returns the DNS server port, running flag and recorded startup time.
///
/// # Errors
///
/// Never returns `Err`; the `Result` is the Tauri command signature.
#[tauri::command]
pub fn dns_get_server_info(
	dns_port: State<DNSPort>,
) -> Result<DNSServerInfo, String> {
	let port = dns_port.0;

	let is_running = port > 0;

	Ok(DNSServerInfo { is_running, port, startup_time: StartupTime::Get::Fn() })
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::DTO::{
		DNSServerInfo::DTODNSServerInfo as DNSServerInfo,
		StartupTime,
	},
};
