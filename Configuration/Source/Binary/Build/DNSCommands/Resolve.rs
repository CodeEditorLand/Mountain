//! # Mountain::Binary::Build::DNSCommands::Resolve
//!
//! ## What this is
//!
//! Tauri command `dns_resolve`: manual resolution helper for the diagnostic
//! panel; `editor.land` zone names resolve to `127.0.0.1` (TTL 3600),
//! allowlisted external domains (e.g. `update.editor.land.`) to the TEST-NET-1
//! placeholder `192.0.2.1` (TTL 300).
//!
//! ## What it refuses
//!
//! - A stopped server (`dns_port == 0`): `"DNS server is not running"`; other
//!   domains: `succeeded: false` with `"Domain not in forward allowlist"`.

use tauri::State;

use crate::Binary::Build::{
	DNSCommands::DNSResolutionResult::Struct as DNSResolutionResult,
	Scheme::DNSPort,
};

#[tauri::command]
pub fn dns_resolve(
	domain:String,

	dns_port:State<DNSPort>,
) -> Result<DNSResolutionResult, String> {
	if dns_port.0 == 0 {
		return Err("DNS server is not running".to_string());
	}

	if domain.ends_with("editor.land") || domain.ends_with("editor.land.") {
		return Ok(DNSResolutionResult {
			domain:domain.clone(),
			record_type:"A".to_string(),
			addresses:vec!["127.0.0.1".to_string()],
			ttl:3600,
			succeeded:true,
			error:None,
		});
	}

	let allowlist = vec!["update.editor.land."];

	let is_allowed = allowlist.iter().any(|d| {
		let test_domain = if domain.ends_with('.') {
			domain.clone()
		} else {
			format!("{}.", domain)
		};

		test_domain == *d || test_domain.ends_with(d)
	});

	if !is_allowed {
		return Ok(DNSResolutionResult {
			domain:domain.clone(),
			record_type:"A".to_string(),
			addresses:vec![],
			ttl:0,
			succeeded:false,
			error:Some("Domain not in forward allowlist".to_string()),
		});
	}

	Ok(DNSResolutionResult {
		domain:domain.clone(),
		record_type:"A".to_string(),
		addresses:vec!["192.0.2.1".to_string()],
		ttl:300,
		succeeded:true,
		error:None,
	})
}
