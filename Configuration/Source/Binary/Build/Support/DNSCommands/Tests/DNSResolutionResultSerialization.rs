//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSResolutionResultSerialization: resolution round-trip

use super::super::DTO::DNSResolutionResult::Struct as DNSResolutionResult;

/// Proves `DNSResolutionResult` JSON round-trip preserves domain, record
/// type, addresses, TTL, success flag and `None` error.
#[test]
fn Fn() {
	let result = DNSResolutionResult {
		addresses:vec!["127.0.0.1".to_string()],

		domain:"code.editor.land.".to_string(),

		error:None,

		record_type:"A".to_string(),

		succeeded:true,

		ttl:3600,
	};

	let json = serde_json::to_string(&result).unwrap();

	let deserialized:DNSResolutionResult =
		serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.domain, "code.editor.land.");

	assert_eq!(deserialized.record_type, "A");

	assert_eq!(deserialized.addresses.len(), 1);

	assert_eq!(deserialized.addresses[0], "127.0.0.1");

	assert_eq!(deserialized.ttl, 3600);

	assert!(deserialized.succeeded);

	assert!(deserialized.error.is_none());
}
