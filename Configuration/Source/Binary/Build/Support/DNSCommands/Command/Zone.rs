//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command::Zone: static zone snapshot command
//!
//! ## Contract
//!
//! - `dns_get_zone_info(<DNSPort>) -> Result<ZoneInfo, String>`: returns the
//!   static `editor.land.` snapshot with SOA, NS, DNSKEY, `ns1`/`code`/`api`
//!   and wildcard A records plus four RRSIG records, `has_dnssec: true` and
//!   `record_count` equal to the record list length.
//! - Refuses a stopped server when `dns_port.0 == 0` with `Err("DNS server is
//!   not running")` (mechanism: early `if` return over `Result`).
//!
//! ## Limits
//!
//! - Static fixture data; it does not read the zone from Mist or Hickory.
//! - RRSIG payloads are placeholder strings with zeroed fields.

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

	let mut records = vec![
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

	let rrsig_types = vec!["SOA", "NS", "DNSKEY", "A"];

	for rtype in rrsig_types {
		records.push(ZoneRecord {
			data:format!(
				"{} 13 2 432000 {} {} {} editor.land.",

				rtype, 0, 0, 0
			),
			name:"editor.land.".to_string(),
			record_type:"RRSIG".to_string(),
			ttl:432000,
		});
	}

	let record_count = records.len();

	Ok(ZoneInfo {
		has_dnssec:true,
		origin:"editor.land.".to_string(),
		record_count,
		records,
	})
}

use tauri::State;

use crate::Binary::Build::{
	Builder::Scheme::DNSPort::Struct as DNSPort,
	Support::DNSCommands::DTO::{
		ZoneInfo::Struct as ZoneInfo,
		ZoneRecord::Struct as ZoneRecord,
	},
};
