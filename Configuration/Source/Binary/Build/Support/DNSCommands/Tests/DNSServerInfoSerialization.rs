//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSServerInfoSerialization: server info round-trip
//!
//! ## Contract
//!
//! - `DNSServerInfo` round-trips through JSON preserving port, running flag and
//!   startup time; the re-serialised form is byte-identical.

/// Proves `DNSServerInfo` JSON round-trip is lossless.
#[test]
fn Fn() {
	let info = DNSServerInfo {
		is_running: true,

		port: 5380,

		startup_time: "2024-01-01T00:00:00Z".to_string(),
	};

	let json = serde_json::to_string(&info).unwrap();

	let deserialized: DNSServerInfo = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.port, info.port);

	assert_eq!(deserialized.is_running, info.is_running);

	assert_eq!(deserialized.startup_time, info.startup_time);

	assert_eq!(serde_json::to_string(&deserialized).unwrap(), json);
}

use super::super::DTO::DNSServerInfo::DTODNSServerInfo as DNSServerInfo;
