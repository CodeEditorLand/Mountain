//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSHealthStatusSerialization: health snapshot round-trip

/// Proves `DNSHealthStatus` JSON round-trip preserves status strings and
/// `None` last error.
#[test]
fn Fn() {

	let health = DNSHealthStatus {
		forward_status:"active".to_string(),

		last_error:None,

		server_status:"running".to_string(),

		zone_status:"active".to_string(),
	};

	let json = serde_json::to_string(&health).unwrap();

	let deserialized:DNSHealthStatus = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.server_status, "running");

	assert_eq!(deserialized.zone_status, "active");

	assert_eq!(deserialized.forward_status, "active");

	assert!(deserialized.last_error.is_none());
}

use super::super::DTO::DNSHealthStatus::Struct as DNSHealthStatus;
