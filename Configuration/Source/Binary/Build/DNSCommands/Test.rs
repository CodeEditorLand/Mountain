//! # Mountain::Binary::Build::DNSCommands::Test
//!
//! ## What this is
//!
//! `dns_test_resolution` Tauri command: thin wrapper over `dns_resolve` that
//! flattens the result to `result.succeeded` for automated health-check loops.
//!
//! ## What it refuses
//!
//! - Failed resolutions: reported as `false` rather than an error.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::Resolve::dns_resolve,
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_test_resolution(
	domain:String,

	dns_port:State<DNSPort>,
) -> Result<bool, String> {
	let result = dns_resolve(domain, dns_port)?;

	Ok(result.succeeded)
}
