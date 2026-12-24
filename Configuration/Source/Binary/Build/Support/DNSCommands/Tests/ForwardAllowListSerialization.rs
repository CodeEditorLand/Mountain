//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::ForwardAllowListSerialization: allowlist round-trip

use super::super::DTO::ForwardAllowList::Struct as ForwardAllowList;

/// Proves `ForwardAllowList` JSON round-trip preserves its domain list.
#[test]
fn Fn() {
	let allowlist = ForwardAllowList {
		domains:vec!["update.editor.land.".to_string()],
	};

	let json = serde_json::to_string(&allowlist).unwrap();

	let deserialized:ForwardAllowList =
		serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.domains.len(), 1);

	assert_eq!(deserialized.domains[0], "update.editor.land.");
}
