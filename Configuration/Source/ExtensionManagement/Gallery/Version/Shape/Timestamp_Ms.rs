//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::Timestamp_Ms: Timestamp_Ms

/// Milliseconds since the Unix epoch for a registry ISO-8601 timestamp, or
/// `0` when the field is absent or unparseable.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Value:&Value) -> u64 {

	let Text = match Value.as_str() {
		Some(Text) => Text,

		None => {
			return 0;
		},
	};

	match chrono::DateTime::parse_from_rfc3339(Text) {
		Ok(Parsed) => {
			let Millis = Parsed.timestamp_millis();

			match Millis < 0 {
				true => 0,

				false => Millis as u64,
			}
		},

		Err(_) => 0,
	}
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
