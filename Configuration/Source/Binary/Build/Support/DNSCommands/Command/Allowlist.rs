//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Allowlist: forward allowlist command
//!
//! ## Contract
//!
//! - `dns_get_forward_allowlist(<DNSPort>) -> Result<ForwardAllowList,
//!   String>`: returns the fixed allowlist `["update.editor.land."]` when the
//!   DNS port is nonzero.
//! - Refuses a stopped server when `dns_port.0 == 0` with `Err("DNS server is
//!   not running")` (mechanism: early `if` return over `Result`).
//!
//! ## Limits
//!
//! - Returns a hard-coded list; it does not query Mist or the running server.
//! - `dns_port` is checked only for zero.

/// Returns the external domains the DNS forwarder may query.
///
/// # Errors
///
/// Returns `"DNS server is not running"` when `dns_port.0 == 0`.
#[tauri::command]
pub fn dns_get_forward_allowlist(
	dns_port: State<DNSPort>,
) -> Result<ForwardAllowList, String> {
	if dns_port.0 == 0 {
		return Err("DNS server is not running".to_string());
	}

	Ok(ForwardAllowList { domains: vec!["update.editor.land.".to_string()] })
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::DTO::ForwardAllowList::DTOForwardAllowList as ForwardAllowList,
};
