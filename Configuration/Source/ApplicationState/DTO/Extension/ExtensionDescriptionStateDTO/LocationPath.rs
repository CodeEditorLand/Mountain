//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath: LocationPath

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// Converts an `ExtensionLocation` value to a native filesystem path.
///
/// Accepts the canonical `file://` URL string, a legacy `{ external }` /
/// `{ href }` / `{ fsPath }` / `{ path }` object and a bare path. A
/// `{ authority, path }` object is combined into a UNC-style path before
/// conversion.
pub fn Fn(Location:&Value) -> Option<std::path::PathBuf> {
	let (Authority, Text) = match Location {
		Value::String(Text) => (None, Text.as_str()),

		Value::Object(Map) => {
			if let Some(External) = Map.get("external").and_then(Value::as_str)
			{
				(None, External)
			} else if let Some(Href) = Map.get("href").and_then(Value::as_str) {
				(None, Href)
			} else if let Some(FsPath) =
				Map.get("fsPath").and_then(Value::as_str)
			{
				(None, FsPath)
			} else {
				let Path = Map.get("path").and_then(Value::as_str)?;

				let Authority = Map
					.get("authority")
					.and_then(Value::as_str)
					.filter(|Each| !Each.is_empty());

				(Authority, Path)
			}
		},

		_ => return None,
	};

	let Combined;

	let Text = match Authority {
		Some(Authority) if Text.starts_with('/') => {
			Combined = format!("//{Authority}{Text}");

			Combined.as_str()
		},

		_ => Text,
	};

	Some(crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Text))
}
