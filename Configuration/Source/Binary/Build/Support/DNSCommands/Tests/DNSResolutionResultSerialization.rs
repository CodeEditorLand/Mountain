//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSResolutionResultSerialization: resolution round-trip
//!
//! ## Contract
//!
//! - `DNSResolutionResult` round-trips through JSON preserving every field and
//!   keeps its wire keys (`domain`, `record_type`, `addresses`, `ttl`,
//!   `succeeded`, `error`), with an absent error serialised as `null`.

/// Proves `DNSResolutionResult` JSON round-trip is lossless and keeps the wire
/// shape.
#[test]
fn Fn() {
	let result = DNSResolutionResult {
		addresses: vec!["127.0.0.1".to_string()],

		domain: "code.editor.land.".to_string(),

		error: None,

		record_type: "A".to_string(),

		succeeded: true,

		ttl: 3600,
	};

	let json = serde_json::to_string(&result).unwrap();

	for Key in
		["domain", "record_type", "addresses", "ttl", "succeeded", "error"]
	{
		assert!(
			json.contains(&format!("\"{Key}\":")),
			"missing wire key {Key}"
		);
	}

	let deserialized: DNSResolutionResult =
		serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.domain, result.domain);

	assert_eq!(deserialized.record_type, result.record_type);

	assert_eq!(deserialized.addresses, result.addresses);

	assert_eq!(deserialized.ttl, result.ttl);

	assert_eq!(deserialized.succeeded, result.succeeded);

	assert!(deserialized.error.is_none());

	assert_eq!(serde_json::to_string(&deserialized).unwrap(), json);
}

use super::super::DTO::DNSResolutionResult::DTODNSResolutionResult as DNSResolutionResult;
