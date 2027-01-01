//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::ForwardAllowListSerialization: allowlist round-trip
//!
//! ## Contract
//!
//! - `ForwardAllowList` round-trips through JSON preserving its domain list
//!   under the `domains` wire key; the re-serialised form is byte-identical.

/// Proves `ForwardAllowList` JSON round-trip is lossless.
#[test]
fn Fn() {
	let allowlist =
		ForwardAllowList { domains: vec!["update.editor.land.".to_string()] };

	let json = serde_json::to_string(&allowlist).unwrap();

	assert!(json.contains("\"domains\":"));

	let deserialized: ForwardAllowList = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.domains, allowlist.domains);

	assert_eq!(serde_json::to_string(&deserialized).unwrap(), json);
}

use super::super::DTO::ForwardAllowList::DTOForwardAllowList as ForwardAllowList;
