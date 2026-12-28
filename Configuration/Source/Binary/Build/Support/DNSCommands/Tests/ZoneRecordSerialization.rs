//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests::ZoneRecordSerialization: zone record round-trip

/// Proves `ZoneRecord` JSON round-trip preserves name, type, TTL and data.
#[test]
fn Fn() {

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

use super::super::DTO::ZoneRecord::Struct as ZoneRecord;
