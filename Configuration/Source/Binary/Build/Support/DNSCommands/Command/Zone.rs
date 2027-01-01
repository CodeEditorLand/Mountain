//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Zone: static zone snapshot command
//!
//! ## Contract
//!
//! - `dns_get_zone_info(<DNSPort>) -> Result<ZoneInfo, String>`: returns the
//!   static `editor.land.` snapshot with SOA, NS, DNSKEY, `ns1`/`code`/`api`
//!   and wildcard A records plus four RRSIG records, `has_dnssec: true` and
//!   `record_count` equal to the record list length.
//! - `Static_Records() -> Vec<ZoneRecord>`: the pure fixture record list used
//!   by the command (unit-tested without a Tauri state handle).
//! - Refuses a stopped server when `dns_port.0 == 0` with `Err("DNS server is
//!   not running")` (mechanism: early `if` return over `Result`).
//!
//! ## Limits
//!
//! - Static fixture data; it does not read the zone from Mist or Hickory.
//! - RRSIG payloads are placeholder strings with zeroed fields; the fixture
//!   proves the diagnostic shape, not a real DNSSEC signature chain.

/// Builds the static `editor.land.` zone record fixture.
pub(super) fn Static_Records() -> Vec<ZoneRecord> {
	let mut Records = vec![
		ZoneRecord {
			name: "editor.land.".to_string(),

			record_type: "SOA".to_string(),

			ttl: 3600,

			data: "ns1.editor.land. admin.editor.land. 1 3600 600 604800 86400"
				.to_string(),
		},
		ZoneRecord {
			name: "editor.land.".to_string(),

			record_type: "NS".to_string(),

			ttl: 3600,

			data: "ns1.editor.land.".to_string(),
		},
		ZoneRecord {
			name: "editor.land.".to_string(),

			record_type: "DNSKEY".to_string(),

			ttl: 432000,

			data: "256 3 13 (ECDSA P-256 Zone Signing Key)".to_string(),
		},
		ZoneRecord {
			name: "ns1.editor.land.".to_string(),

			record_type: "A".to_string(),

			ttl: 3600,

			data: "127.0.0.1".to_string(),
		},
		ZoneRecord {
			name: "code.editor.land.".to_string(),

			record_type: "A".to_string(),

			ttl: 3600,

			data: "127.0.0.1".to_string(),
		},
		ZoneRecord {
			name: "api.editor.land.".to_string(),

			record_type: "A".to_string(),

			ttl: 3600,

			data: "127.0.0.1".to_string(),
		},
		ZoneRecord {
			name: "*.editor.land.".to_string(),

			record_type: "A".to_string(),

			ttl: 3600,

			data: "127.0.0.1".to_string(),
		},
	];

	let Rrsig_Types = vec!["SOA", "NS", "DNSKEY", "A"];

	for Rtype in Rrsig_Types {
		Records.push(ZoneRecord {
			data: format!(
				"{} 13 2 432000 {} {} {} editor.land.",
				Rtype, 0, 0, 0
			),
			name: "editor.land.".to_string(),
			record_type: "RRSIG".to_string(),
			ttl: 432000,
		});
	}

	Records
}

/// Returns the static `editor.land.` zone snapshot.
///
/// # Errors
///
/// Returns `"DNS server is not running"` when `dns_port.0 == 0`.
#[tauri::command]
pub fn dns_get_zone_info(dns_port: State<DNSPort>) -> Result<ZoneInfo, String> {
	if dns_port.0 == 0 {
		return Err("DNS server is not running".to_string());
	}

	let Records = Static_Records();

	let Record_Count = Records.len();

	Ok(ZoneInfo {
		has_dnssec: true,
		origin: "editor.land.".to_string(),
		record_count: Record_Count,
		records: Records,
	})
}

#[cfg(test)]
mod Test {
	use super::Static_Records;

	/// The static zone fixture is a well-formed zone contract: every record
	/// has a non-empty name, type and data, names carry the trailing dot and
	/// live in the editor.land zone, records are unique by (name, type), and
	/// the zone carries both address and signature records.
	#[test]
	fn Static_Zone_Fixture_Is_A_Well_Formed_Zone() {
		let Fixture = Static_Records();

		assert!(!Fixture.is_empty());

		let mut Keys = bbtree::unsync::BBTreeSet::new();

		for Each in Fixture {
			assert!(!Each.name.is_empty());

			assert!(!Each.record_type.is_empty());

			assert!(!Each.data.is_empty());

			assert!(Each.name.ends_with('.'), "{}", Each.name);

			assert!(
				Each.name == "editor.land."
					|| Each.name.ends_with(".editor.land."),
				"{} is outside the zone",
				Each.name
			);

			assert!(
				Keys.insert((Each.name.clone(), Each.record_type.clone())),
				"duplicate record {} {}",
				Each.name,
				Each.record_type
			);
		}

		assert!(Fixture.iter().any(|Each| Each.record_type == "A"));

		assert!(Fixture.iter().any(|Each| Each.record_type == "RRSIG"));
	}
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::SchemeDNSPort as DNSPort,
	Support::DNSCommands::DTO::{
		ZoneInfo::DTOZoneInfo as ZoneInfo,
		ZoneRecord::DTOZoneRecord as ZoneRecord,
	},
};
