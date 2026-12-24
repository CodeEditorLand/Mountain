//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::BytesOf: buffer-shaped value decoder

/// Decodes a buffer-shaped JSON value into bytes: padded base64 string, byte
/// array, numeric-key map (JSON.stringify of a `Uint8Array`) or an envelope
/// (`buffer`/`valueBytes`/`bytes`/`base64`/`data`/`value`).
pub(in super::super) fn Fn(Raw:&Value) -> Option<Vec<u8>> {
	match Raw {
		Value::String(Text) => {
			let Compact:String = Text
				.chars()
				.filter(|Character| !Character.is_whitespace())
				.collect();

			let LooksBase64 = !Compact.is_empty()
				&& Compact.len() % 4 == 0
				&& Compact.chars().all(|Character| {
					Character.is_ascii_alphanumeric()
						|| Character == '+'
						|| Character == '/'
						|| Character == '='
				});

			if LooksBase64 {
				Some(
					B64.decode(&Compact)
						.unwrap_or_else(|_| Text.as_bytes().to_vec()),
				)
			} else {
				Some(Text.as_bytes().to_vec())
			}
		},

		Value::Array(Items) => {
			if Items.iter().all(Value::is_number) {
				Some(
					Items
						.iter()
						.filter_map(Value::as_u64)
						.map(|Number| Number as u8)
						.collect(),
				)
			} else {
				None
			}
		},

		Value::Object(Object) => {
			let NumericKeys = !Object.is_empty()
				&& Object.keys().all(|Key| {
					Key.chars().all(|Character| Character.is_ascii_digit())
				});

			if NumericKeys {
				let Length = Object
					.keys()
					.filter_map(|Key| Key.parse::<usize>().ok())
					.max()
					.map(|Maximum| Maximum + 1)
					.unwrap_or(0);

				let mut Bytes = vec![0u8; Length];

				for (Key, Field) in Object {
					if let Ok(Index) = Key.parse::<usize>() {
						if Index < Length {
							Bytes[Index] = Field.as_u64().unwrap_or(0) as u8;
						}
					}
				}

				return Some(Bytes);
			}

			for Field in [
				"buffer",
				"valueBytes",
				"ValueBytes",
				"bytes",
				"base64",
				"data",
				"value",
				"Value",
			] {
				if let Some(Inner) = Object.get(Field) {
					if let Some(Bytes) = Fn(Inner) {
						return Some(Bytes);
					}
				}
			}

			None
		},

		_ => None,
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use serde_json::Value;
