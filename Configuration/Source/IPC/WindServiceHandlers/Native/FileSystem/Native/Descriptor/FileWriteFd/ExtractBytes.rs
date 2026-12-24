//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::ExtractBytes: decode wire bytes
//!

use serde_json::Value;

/// Recovers raw bytes from any of the JSON shapes a VSBuffer takes on the
/// wire. Returns `None` when the value is not one of those shapes or an index
/// map is malformed.
pub(super) fn Fn(Data:&Value) -> Option<Vec<u8>> {
	match Data.as_array() {
		Some(Array) => {
			return Some(
				Array
					.iter()
					.filter_map(Value::as_u64)
					.map(|B| B as u8)
					.collect(),
			);
		},

		None => {},
	}

	match Data.as_object() {
		Some(Object) => {
			match M!(Object |> Key("buffer")) {
				Some(Inner) => {
					return Fn(Inner);
				},

				None => {},
			}

			match M!(Object |> Key("data")) {
				Some(Inner) => {
					return Fn(Inner);
				},

				None => {},
			}

			// Uint8Array stringified as an index map: keys "0".."N-1".
			if !Object.is_empty()
				&& Object.keys().all(|K| K.bytes().all(|B| B.is_ascii_digit()))
			{
				let mut Bytes = vec![0u8; Object.len()];

				for (Key, Val) in Object {
					let Index:usize = Key.parse().ok()?;

					if Index >= Bytes.len() {
						return None;
					}

					Bytes[Index] = Val.as_u64()? as u8;
				}

				return Some(Bytes);
			}
		},

		None => {},
	}

	None
}
