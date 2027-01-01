//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSHealthStatusSerialization: health snapshot round-trip
//!
//! ## Contract
//!
//! - `DNSHealthStatus` round-trips through JSON preserving the three status
//!   strings and the absent last error (`null`), and the re-serialised form is
//!   byte-identical.

/// Proves `DNSHealthStatus` JSON round-trip is lossless.
#[test]
fn Fn() {
	let health = DNSHealthStatus {
		forward_status: "active".to_string(),

		last_error: None,

		server_status: "running".to_string(),

		zone_status: "active".to_string(),
	};

	let json = serde_json::to_string(&health).unwrap();

	let deserialized: DNSHealthStatus = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.server_status, health.server_status);

	assert_eq!(deserialized.zone_status, health.zone_status);

	assert_eq!(deserialized.forward_status, health.forward_status);

	assert!(deserialized.last_error.is_none());

	assert_eq!(serde_json::to_string(&deserialized).unwrap(), json);
}

use super::super::DTO::DNSHealthStatus::DTODNSHealthStatus as DNSHealthStatus;
