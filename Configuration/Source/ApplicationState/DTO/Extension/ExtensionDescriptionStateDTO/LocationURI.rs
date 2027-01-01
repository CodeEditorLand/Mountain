//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationURI: LocationURI

/// Renders an `ExtensionLocation` value as a `file://` URL string.
///
/// An existing `file://` string (the canonical producer form) is returned
/// unchanged; other shapes are converted through `LocationPath`.
pub fn Fn(Location:&Value) -> Option<String> {

	match Location {
		Value::String(Text)

			if Text.starts_with("file://")

				&& Hosted::URL::Is_File::Fn(Text) =>
		{
			// Keep a canonical URL string as produced by the scanner; a
			// malformed legacy `file://C:\...` falls through to the path
			// conversion below.
			return Some(Text.clone());
		},

		Value::Object(Map) => {
			for Key in ["external", "href"] {
				if let Some(Text) = Map.get(Key).and_then(Value::as_str) {
					if Text.starts_with("file://")

						&& Hosted::URL::Is_File::Fn(Text)

					{
						return Some(Text.to_string());
					}
				}
			}
		},

		_ => {},
	}

	LocationPath(Location)
		.map(|Path| crate::VSCode::base::common::uri::URI::file::URL::Fn(&Path))
}

use serde::Deserialize;

use serde::Serialize;

use serde_json::Value;

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath::Fn as LocationPath;
