//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Identifier_From_Value::Fn: Identifier_From_Value

/// The extension identifier one value names: a string, its `id` field, its
/// `identifier.id` envelope, a `publisher.publisherName` + `name` pair or an
/// `extension` wrapper around any of those.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Value:&Value,
) -> Option<String> {

	match Value {
		Value::String(ID) => Some(ID.clone()),

		Other => {
			if let Some(ID) = Other.get("id").and_then(Value::as_str) {
				return Some(ID.to_string());
			}

			if let Some(ID) = Other
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)

			{
				return Some(ID.to_string());
			}

			if let (Some(Publisher), Some(Name)) = (
				Other
					.get("publisher")
					.and_then(|Publisher| Publisher.get("publisherName"))
					.and_then(Value::as_str),

				Other.get("name").and_then(Value::as_str),
			) {
				return Some(format!("{Publisher}.{Name}"));
			}

			Other.get("extension").and_then(Fn)
		},
	}
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
