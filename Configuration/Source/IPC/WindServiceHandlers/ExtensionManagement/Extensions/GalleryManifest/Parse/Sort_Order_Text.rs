//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Sort_Order_Text::Fn: Sort_Order_Text

/// The sort order of an argument: an enum name, `asc`/`desc`, or the numeric
/// `SortOrder` value (`1` ascending, `2` descending).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Value: &Value,
) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => {
			match Number.as_u64() {
				Some(1) => String::from("asc"),

				Some(2) => String::from("desc"),

				_ => String::new(),
			}
		},

		_ => String::new(),
	}
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
