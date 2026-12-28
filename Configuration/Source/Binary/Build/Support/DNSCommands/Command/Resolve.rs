//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Resolve: diagnostic resolve command
//!
//! ## Contract
//!
//! - `dns_resolve(<Domain>, <DNSPort>) -> Result<DNSResolutionResult, String>`:
//!   answers `192.0.2.1` (TTL 300) for `update.editor.land` and its subdomains,
//!   `127.0.0.1` (TTL 3600) for `editor.land` and its subdomains, and an
//!   unresolved result otherwise. Matching is case-insensitive, tolerates a
//!   trailing dot and requires a DNS label boundary (`noteditor.land` is not in
//!   the zone).
//! - Refuses a stopped server when `dns_port.0 == 0` with `Err("DNS server is
//!   not running")` (mechanism: early `if` return over `Result`).
//! - Refuses an unlisted domain by returning `Ok` with `succeeded: false`,
//!   empty `addresses`, `ttl: 0` and error `"Domain not in forward allowlist"`
//!   (mechanism: `Answer` fallthrough).
//!
//! ## Limits
//!
//! - Static diagnostic answers only; it performs no DNS lookup and does not
//!   contact the Mist server or Hickory.
//! - The `update.editor.land` answer is checked before the general
//!   `editor.land` zone answer so the forward allowlist entry wins.

/// Returns whether `Domain` is `editor.land` or a subdomain of it.
fn In_Editor_Land(Domain:&str) -> bool {

	let Trimmed = Domain.trim().trim_end_matches('.');

	Trimmed.eq_ignore_ascii_case("editor.land")

		|| Hosted::Text::Ends_Ignore_ASCII_Case::Fn(Trimmed, ".editor.land")
}

/// Returns whether `Domain` is `update.editor.land` or a subdomain of it.
fn In_Update_Editor_Land(Domain:&str) -> bool {

	let Trimmed = Domain.trim().trim_end_matches('.');

	Trimmed.eq_ignore_ascii_case("update.editor.land")

		|| Hosted::Text::Ends_Ignore_ASCII_Case::Fn(
			Trimmed,

			".update.editor.land",
		)
}

/// Builds the diagnostic answer for `Domain` (no server-port check).
pub(super) fn Answer(Domain:&str) -> DNSResolutionResult {

	if In_Update_Editor_Land(Domain) {
		return DNSResolutionResult {
			addresses:vec!["192.0.2.1".to_string()],

			domain:Domain.to_string(),

			error:None,

			record_type:"A".to_string(),

			succeeded:true,

			ttl:300,
		};
	}

	if In_Editor_Land(Domain) {
		return DNSResolutionResult {
			addresses:vec!["127.0.0.1".to_string()],

			domain:Domain.to_string(),

			error:None,

			record_type:"A".to_string(),

			succeeded:true,

			ttl:3600,
		};
	}

	DNSResolutionResult {
		addresses:vec![],

		domain:Domain.to_string(),

		error:Some("Domain not in forward allowlist".to_string()),

		record_type:"A".to_string(),

		succeeded:false,

		ttl:0,
	}
}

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

	Ok(Answer(&domain))
}

#[cfg(test)]
mod Test {
	use super::Answer;

	#[test]
	fn Update_Host_Uses_Forward_Allowlist_Answer() {
		let Result = Answer("update.editor.land.");

		assert!(Result.succeeded);

		assert_eq!(Result.addresses, vec![String::from("192.0.2.1")]);

		assert_eq!(Result.ttl, 300);

		assert!(Result.error.is_none());
	}

	#[test]
	fn Update_Subdomain_Also_Uses_Forward_Answer() {
		let Result = Answer("cdn.update.editor.land");

		assert!(Result.succeeded);

		assert_eq!(Result.addresses, vec![String::from("192.0.2.1")]);
	}

	#[test]
	fn Editor_Land_And_Subdomains_Answer_Loopback() {
		for Domain in ["editor.land", "code.editor.land.", "A.EDITOR.LAND"] {
			let Result = Answer(Domain);

			assert!(Result.succeeded, "{Domain} should resolve");

			assert_eq!(Result.addresses, vec![String::from("127.0.0.1")]);

			assert_eq!(Result.ttl, 3600);
		}
	}

	#[test]
	fn Label_Boundary_Is_Required() {
		let Result = Answer("noteditor.land");

		assert!(!Result.succeeded);

		assert!(Result.addresses.is_empty());

		assert_eq!(Result.ttl, 0);

		assert_eq!(
			Result.error.as_deref(),

			Some("Domain not in forward allowlist")
		);
	}

	#[test]
	fn Unlisted_Domain_Is_Refused_By_Answer() {
		let Result = Answer("example.com");

		assert!(!Result.succeeded);

		assert_eq!(Result.ttl, 0);

		assert!(Result.addresses.is_empty());
	}
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::Struct as DNSPort,
	Support::DNSCommands::DTO::DNSResolutionResult::Struct as DNSResolutionResult,
};
