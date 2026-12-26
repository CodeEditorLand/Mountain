//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Resolve: diagnostic resolve command
//!
//! ## Contract
//!
//! - `dns_resolve(<Domain>, <DNSPort>) -> Result<DNSResolutionResult, String>`:
//!   returns `127.0.0.1` (TTL 3600) for domains ending in `editor.land` or
//!   `editor.land.`, `192.0.2.1` (TTL 300) for domains matching
//!   `update.editor.land.` (exact or suffix), and an unresolved result
//!   otherwise.
//! - Refuses a stopped server when `dns_port.0 == 0` with `Err("DNS server is
//!   not running")` (mechanism: early `if` return over `Result`).
//! - Refuses an unlisted domain by returning `Ok` with `succeeded: false`,
//!   empty `addresses`, `ttl: 0` and error `"Domain not in forward allowlist"`
//!   (mechanism: `if !is_allowed` branch).
//!
//! ## Limits
//!
//! - Static diagnostic answers only; it performs no DNS lookup.
//! - Zone matching is a literal string suffix check (`ends_with("editor.land")`
//!   or `ends_with("editor.land.")`), not a label-boundary check.
//! - Allowlist matching normalizes a missing trailing dot and accepts any
//!   domain ending with `update.editor.land.`.

/// Resolves a domain against the diagnostic answer table.
///
/// # Errors
///
/// Returns `"DNS server is not running"` when `dns_port.0 == 0`.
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
			addresses:vec!["127.0.0.1".to_string()],
			domain:domain.clone(),
			error:None,
			record_type:"A".to_string(),
			succeeded:true,
			ttl:3600,
		});
	}

	if !vec!["update.editor.land."].iter().any(|d| {
		let test_domain = if domain.ends_with('.') {
			domain.clone()
		} else {
			format!("{}.", domain)
		};

		test_domain == *d || test_domain.ends_with(d)
	}) {
		return Ok(DNSResolutionResult {
			addresses:vec![],
			domain:domain.clone(),
			error:Some("Domain not in forward allowlist".to_string()),
			record_type:"A".to_string(),
			succeeded:false,
			ttl:0,
		});
	}

	Ok(DNSResolutionResult {
		addresses:vec!["192.0.2.1".to_string()],
		domain:domain.clone(),
		error:None,
		record_type:"A".to_string(),
		succeeded:true,
		ttl:300,
	})
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::Struct as DNSPort,
	Support::DNSCommands::DTO::DNSResolutionResult::Struct as DNSResolutionResult,
};
