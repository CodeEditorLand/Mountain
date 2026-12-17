//! # Mountain::Binary::Build::DNSCommands::Allowlist
//!
//! ## What this is
//!
//! `dns_get_forward_allowlist` Tauri command: returns the external domains the
//! forwarder is allowed to query (`update.editor.land.`).
//!
//! ## What it refuses
//!
//! - A stopped DNS server (`dns_port == 0`): returns the error `"DNS server is
//!   not running"`.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::ForwardAllowList::Struct as ForwardAllowList,
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_get_forward_allowlist(
	dns_port:State<DNSPort>,
) -> Result<ForwardAllowList, String> {
	if dns_port.0 == 0 {
		return Err("DNS server is not running".to_string());
	}

	Ok(ForwardAllowList { domains:vec!["update.editor.land.".to_string()] })
}
