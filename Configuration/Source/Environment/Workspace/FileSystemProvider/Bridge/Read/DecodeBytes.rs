//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::DecodeBytes: decodes a `fs.readFile` reply into raw bytes

/// Decodes a `fs.readFile` reply into raw bytes.
///
/// # Errors
///
/// Returns `Err` when the reply is not a base64 string, a byte array, a
/// `{buffer}` / `{data}` wrapper, or a numeric-keyed byte object.
pub fn Fn(Reply: &Value) -> Result<Vec<u8>, String> {
	match Reply {
		Value::String(Text) => {
			M!((STANDARD
				.decode(Text)) |> Context("invalid base64 reply"))
		},

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				match Item.as_u64() {
					Some(Number) if Number <= 255 => {
						Bytes.push(Number as u8);
					},

					_ => {
						return Err(
							"reply array contains a non-byte value".to_string()
						);
					},
				}
			}

			Ok(Bytes)
		},

		Value::Object(Map) => {
			if let Some(Inner) = Map.get("buffer").or_else(|| Map.get("data")) {
				return Fn(Inner);
			}

			let mut Pairs: Vec<(usize, u8)> = Vec::new();

			for (Key, Each) in Map {
				let Ok(Index) = Key.parse::<usize>() else {
					continue;
				};

				match Each.as_u64() {
					Some(Number) if Number <= 255 => {
						Pairs.push((Index, Number as u8));
					},

					_ => {
						return Err(
							"numeric reply object contains a non-byte value"
								.to_string(),
						);
					},
				}
			}

			if Pairs.is_empty() {
				return Err("reply object is not a buffer".to_string());
			}

			Pairs.sort_by_key(|(Index, _)| *Index);

			Ok(Pairs.into_iter().map(|(_, Byte)| Byte).collect())
		},

		_ => Err("reply is not a buffer".to_string()),
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};
