//! # Mountain::Binary::Build::DNSCommands::Server
//!
//! ## What this is
//!
//! `dns_get_server_info` Tauri command: returns `port`, `is_running`
//! (`port > 0`) and `startup_time`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: read-only status.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::{DNSServerInfo::Struct as DNSServerInfo, StartupTime},
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_get_server_info(
	dns_port:State<DNSPort>,
) -> Result<DNSServerInfo, String> {
	let port = dns_port.0;

	let is_running = port > 0;

	let startup_time = StartupTime::Get::Fn();

	Ok(DNSServerInfo { is_running, port, startup_time })
}
