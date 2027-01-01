//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::ZoneRecordSerialization: zone record round-trip
//!
//! ## Contract
//!
//! - `ZoneRecord` round-trips through JSON preserving name, type, TTL and data;
//!   the re-serialised form is byte-identical.

/// Proves `ZoneRecord` JSON round-trip is lossless.
#[test]
fn Fn() {
	let record = ZoneRecord {
		data: "127.0.0.1".to_string(),

		name: "code.editor.land.".to_string(),

		record_type: "A".to_string(),

		ttl: 3600,
	};

	let json = serde_json::to_string(&record).unwrap();

	let deserialized: ZoneRecord = serde_json::from_str(&json).unwrap();

	assert_eq!(deserialized.name, record.name);

	assert_eq!(deserialized.record_type, record.record_type);

	assert_eq!(deserialized.ttl, record.ttl);

	assert_eq!(deserialized.data, record.data);

	assert_eq!(serde_json::to_string(&deserialized).unwrap(), json);
}

use super::super::DTO::ZoneRecord::DTOZoneRecord as ZoneRecord;
