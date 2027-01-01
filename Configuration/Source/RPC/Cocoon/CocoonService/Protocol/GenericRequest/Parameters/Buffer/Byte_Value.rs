//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Buffer::Byte_Value: raw value to bytes

/// Converts a raw value to bytes.
pub(super) fn Fn(Raw: Option<&Value>) -> Vec<u8> {
	match Raw {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_u64().map(|Number| Number as u8))
				.collect()
		},

		Some(Value::Object(Map)) => {
			if let Some(Inner) = Map.get("buffer").or_else(|| Map.get("data")) {
				return Fn(Some(Inner));
			}

			let mut Pairs: Vec<(usize, u8)> = Map
				.iter()
				.filter_map(|(Key, Each)| {
					Key.parse::<usize>().ok().and_then(|Index| {
						Each.as_u64().map(|Number| (Index, Number as u8))
					})
				})
				.collect();

			Pairs.sort_by_key(|(Index, _)| *Index);

			Pairs.into_iter().map(|(_, Byte)| Byte).collect()
		},

		Some(Value::String(Text)) => STANDARD.decode(Text).unwrap_or_default(),

		_ => Vec::new(),
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
