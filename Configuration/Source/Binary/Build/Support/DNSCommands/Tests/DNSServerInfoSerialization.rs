//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::DNSServerInfoSerialization: server info round-trip

/// Proves `DNSServerInfo` JSON round-trip preserves port, running flag and
/// startup time.
#[test]
fn Fn() {

	let info = DNSServerInfo {
		is_running:true,

		port:5380,

		startup_time:"2024-01-01T00:00:00Z".to_string(),
	};

	let json = serde_json::to_string(&info).unwrap();

	let deserialized:DNSServerInfo = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.port, 5380);

	assert_eq!(deserialized.is_running, true);

	assert_eq!(deserialized.startup_time, "2024-01-01T00:00:00Z");
}

use super::super::DTO::DNSServerInfo::Struct as DNSServerInfo;
