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
			name:"editor.land.".to_string(),

			record_type:"SOA".to_string(),

			ttl:3600,

			data:"ns1.editor.land. admin.editor.land. 1 3600 600 604800 86400"
				.to_string(),
		},

		ZoneRecord {
			name:"editor.land.".to_string(),

			record_type:"NS".to_string(),

			ttl:3600,

			data:"ns1.editor.land.".to_string(),
		},

		ZoneRecord {
			name:"editor.land.".to_string(),

			record_type:"DNSKEY".to_string(),

			ttl:432000,

			data:"256 3 13 (ECDSA P-256 Zone Signing Key)".to_string(),
		},

		ZoneRecord {
			name:"ns1.editor.land.".to_string(),

			record_type:"A".to_string(),

			ttl:3600,

			data:"127.0.0.1".to_string(),
		},

		ZoneRecord {
			name:"code.editor.land.".to_string(),

			record_type:"A".to_string(),

			ttl:3600,

			data:"127.0.0.1".to_string(),
		},

		ZoneRecord {
			name:"api.editor.land.".to_string(),

			record_type:"A".to_string(),

			ttl:3600,

			data:"127.0.0.1".to_string(),
		},

		ZoneRecord {
			name:"*.editor.land.".to_string(),

			record_type:"A".to_string(),

			ttl:3600,

			data:"127.0.0.1".to_string(),
		},
	];

	let Rrsig_Types = vec!["SOA", "NS", "DNSKEY", "A"];

	for Rtype in Rrsig_Types {
		Records.push(ZoneRecord {
			data:format!(
				"{} 13 2 432000 {} {} {} editor.land.",

				Rtype, 0, 0, 0
			),
			name:"editor.land.".to_string(),
			record_type:"RRSIG".to_string(),
			ttl:432000,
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
pub fn dns_get_zone_info(dns_port:State<DNSPort>) -> Result<ZoneInfo, String> {

	if dns_port.0 == 0 {
		return Err("DNS server is not running".to_string());
	}

	let Records = Static_Records();

	let Record_Count = Records.len();

	Ok(ZoneInfo {
		has_dnssec:true,
		origin:"editor.land.".to_string(),
		record_count:Record_Count,
		records:Records,
	})
}

#[cfg(test)]
mod Test {
	use super::Static_Records;

	#[test]
	fn Static_Zone_Fixture_Has_Expected_Shape() {
		let Fixture = Static_Records();

		assert_eq!(Fixture.len(), 11);

		let Names:Vec<&str> =
			Fixture.iter().map(|Each| Each.name.as_str()).collect();

		assert!(Names.contains(&"editor.land."));

		assert!(Names.contains(&"ns1.editor.land."));

		assert!(Names.contains(&"code.editor.land."));

		assert!(Names.contains(&"api.editor.land."));

		assert!(Names.contains(&"*.editor.land."));

		assert_eq!(
			Fixture.iter().filter(|Each| Each.record_type == "RRSIG").count(),

			4
		);

		assert_eq!(
			Fixture.iter().filter(|Each| Each.record_type == "A").count(),

			4
		);
	}
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::Struct as DNSPort,
	Support::DNSCommands::DTO::{
		ZoneInfo::Struct as ZoneInfo,
		ZoneRecord::Struct as ZoneRecord,
	},
};
