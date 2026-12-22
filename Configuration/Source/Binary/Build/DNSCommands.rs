//! # LibraryMountain::Binary::Build::DNSCommands: Mist DNS commands
//!
//! ## Contract
//!
//! - `MUST` declare the DNS DTO modules (`DNSHealthStatus`,
//!   `DNSResolutionResult`, `DNSServerInfo`, `ForwardAllowList`, `StartupTime`,
//!   `ZoneInfo`, `ZoneRecord`) and command modules (`Allowlist`, `Status`,
//!   `Server`, `Zone`, `Health`, `Resolve`, `Test`).
//! - Commands keep their `#[tauri::command]` names for `invoke_handler!`
//!   registration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command and
//!   DTO.
//! - `Tests` proves JSON round-trips for the DTO structs only.
//!
//! Schema index: this file declares its children and holds no production
//! definition of its own.

/// DNS health snapshot DTO returned by `dns_get_health_status`.
pub mod DNSHealthStatus;

/// DNS resolution result DTO returned by `dns_resolve`.
pub mod DNSResolutionResult;

/// Basic DNS server information DTO returned by `dns_get_server_info`.
pub mod DNSServerInfo;

/// Forward allowlist DTO returned by `dns_get_forward_allowlist`.
pub mod ForwardAllowList;

/// Recorded DNS server bind instant.
pub mod StartupTime;

/// Authoritative-zone snapshot DTO returned by `dns_get_zone_info`.
pub mod ZoneInfo;

/// Single DNS zone record DTO.
pub mod ZoneRecord;

/// Tauri command returning the DNS forward allowlist.
pub mod Allowlist;

/// Tauri command returning the aggregated DNS health snapshot.
pub mod Status;

/// Tauri command returning basic DNS server information.
pub mod Server;

/// Tauri command returning the static zone snapshot.
pub mod Zone;

/// Tauri command returning a boolean DNS health check.
pub mod Health;

/// Tauri command resolving one domain against the diagnostic resolver.
pub mod Resolve;

/// Tauri command returning whether one domain resolves.
pub mod Test;

/// Proves the DNS DTO structs round-trip through JSON with their field values
/// preserved.
#[cfg(test)]
mod Tests {
	use super::{
		DNSHealthStatus::Struct as DNSHealthStatus,
		DNSResolutionResult::Struct as DNSResolutionResult,
		DNSServerInfo::Struct as DNSServerInfo,
		ForwardAllowList::Struct as ForwardAllowList,
		ZoneRecord::Struct as ZoneRecord,
	};

	/// Proves `DNSServerInfo` JSON round-trip preserves port, running flag and
	/// startup time.
	#[test]
	fn DNSServerInfoSerialization() {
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

	/// Proves `ZoneRecord` JSON round-trip preserves name, type, TTL and data.
	#[test]
	fn ZoneRecordSerialization() {
		let record = ZoneRecord {
			data:"127.0.0.1".to_string(),

			name:"code.editor.land.".to_string(),

			record_type:"A".to_string(),

			ttl:3600,
		};

		let json = serde_json::to_string(&record).unwrap();

		let deserialized:ZoneRecord = serde_json::from_str(&json).unwrap();

		assert_eq!(deserialized.name, "code.editor.land.");

		assert_eq!(deserialized.record_type, "A");

		assert_eq!(deserialized.ttl, 3600);

		assert_eq!(deserialized.data, "127.0.0.1");
	}

	/// Proves `ForwardAllowList` JSON round-trip preserves its domain list.
	#[test]
	fn ForwardAllowListSerialization() {
		let allowlist = ForwardAllowList {
			domains:vec!["update.editor.land.".to_string()],
		};

		let json = serde_json::to_string(&allowlist).unwrap();

		let deserialized:ForwardAllowList =
			serde_json::from_str(&json).unwrap();

		assert_eq!(deserialized.domains.len(), 1);

		assert_eq!(deserialized.domains[0], "update.editor.land.");
	}

	/// Proves `DNSHealthStatus` JSON round-trip preserves status strings and
	/// `None` last error.
	#[test]
	fn DNSHealthStatusSerialization() {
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

	/// Proves `DNSResolutionResult` JSON round-trip preserves domain, record
	/// type, addresses, TTL, success flag and `None` error.
	#[test]
	fn DNSResolutionResultSerialization() {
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
}
