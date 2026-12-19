//! # Mountain::Binary::Build::DNSCommands: Mist DNS commands
//!
//! ## What this is
//!
//! Tauri commands surfacing the Mist-managed DNS server (Hickory) to the
//! webview: DTOs (`DNSHealthStatus`, `DNSResolutionResult`, `DNSServerInfo`,
//! `ForwardAllowList`, `StartupTime`, `ZoneInfo`, `ZoneRecord`) and commands
//! (`Allowlist`, `Status`, `Server`, `Zone`, `Health`, `Resolve`, `Test`),
//! named 1:1 with `invoke_handler!` registration, plus serialization tests.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command and DTO.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DNSHealthStatus;

pub mod DNSResolutionResult;

pub mod DNSServerInfo;

pub mod ForwardAllowList;

pub mod StartupTime;

pub mod ZoneInfo;

pub mod ZoneRecord;

pub mod Allowlist;

pub mod Status;

pub mod Server;

pub mod Zone;

pub mod Health;

pub mod Resolve;

pub mod Test;

#[cfg(test)]
mod Tests {
	use super::{
		DNSHealthStatus::Struct as DNSHealthStatus,
		DNSResolutionResult::Struct as DNSResolutionResult,
		DNSServerInfo::Struct as DNSServerInfo,
		ForwardAllowList::Struct as ForwardAllowList,
		ZoneRecord::Struct as ZoneRecord,
	};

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
