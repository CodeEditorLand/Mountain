//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardWriteImage::Bytes_From_Args: read image bytes from arguments
//!

/// The byte array in the first argument: a bare array or `{ buffer: array }`.
pub(super) fn Fn(Arguments:&[Value]) -> Vec<u8> {
	let Collect = |Item:&Vec<Value>| -> Vec<u8> {
		Item.iter()
			.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
			.collect()
	};

	match Arguments.first() {
		Some(Value::Array(Item)) => Collect(Item),

		Some(Value::Object(Map)) => {
			match Map.get("buffer") {
				Some(Value::Array(Item)) => Collect(Item),

				_ => Vec::new(),
			}
		},

		_ => Vec::new(),
	}
}

use serde_json::Value;
