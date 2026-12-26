//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationURI: LocationURI

/// Renders an `ExtensionLocation` value as a `file://` URL string.
///
/// An existing `file://` string (the canonical producer form) is returned
/// unchanged; other shapes are converted through `LocationPath`.
pub fn Fn(Location:&Value) -> Option<String> {

	match Location {
		Value::String(Text) if Text.starts_with("file://") => {
			// Keep a canonical URL string as produced by the scanner; a
			// malformed legacy `file://C:\...` falls through to the path
			// conversion below.
			if url::Url::parse(Text)
				.ok()
				.and_then(|URL| URL.to_file_path().ok())
				.is_some()

			{
				return Some(Text.clone());
			}
		},

		Value::Object(Map) => {
			if let Some(External) = Map.get("external").and_then(Value::as_str)

			{
				if External.starts_with("file://")

					&& url::Url::parse(External)
						.ok()
						.and_then(|URL| URL.to_file_path().ok())
						.is_some()

				{
					return Some(External.to_string());
				}
			}

			if let Some(Href) = Map.get("href").and_then(Value::as_str) {
				if Href.starts_with("file://")

					&& url::Url::parse(Href)
						.ok()
						.and_then(|URL| URL.to_file_path().ok())
						.is_some()

				{
					return Some(Href.to_string());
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
