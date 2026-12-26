//! # GenericRequest::FileSystem::Provider::ProviderForward::DirectoryRecords: directory record mapping

/// Maps directory entries to sorted `{name, type}` records.
pub fn Fn(mut Entries:Vec<(String, u8)>) -> Vec<Value> {

	Entries.sort_by(|A, B| A.0.cmp(&B.0));

	Entries
		.into_iter()
		.map(|(Name, Bits)| {
			json!({
				"name": Name,
				"type": match Bits & 2 != 0 { true => 2u32, false => 1u32 },
			})
		})
		.collect()
}

use serde_json::{Value, json};
