//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Test: resolution test command
//!
//! ## Contract
//!
//! - `dns_test_resolution(<Domain>, <DNSPort>) -> Result<bool, String>`: calls
//!   `dns_resolve` and returns `result.succeeded`; propagates its error.
//!
//! ## Limits
//!
//! - Reports an unresolved or non-allowlisted domain as `false`; it does not
//!   return the resolution error detail.
//! - Does not distinguish server failure from resolution failure beyond the
//!   propagated `Err`.

/// Returns whether `domain` resolves through the diagnostic resolver.
///
/// # Errors
///
/// Propagates the error from `dns_resolve`.
#[tauri::command]
pub fn dns_test_resolution(
	domain: String,

	dns_port: State<DNSPort>,
) -> Result<bool, String> {
	let result = dns_resolve(domain, dns_port)?;

	Ok(result.succeeded)
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::Command::Resolve::dns_resolve,
};
