//! `dns_test_resolution` Tauri command - thin wrapper over
//! `dns_resolve` that flattens to a `bool` for automated
//! health-check loops.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::dns_resolve::dns_resolve,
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
