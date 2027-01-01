//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Request::Fn: Asset_Request

/// The identifier, version and asset path of a `getAsset`/`getAssetUri`
/// request. Object form: `{ id | identifier | publisher+name, version?, path |
/// assetPath | file }`; positional form: `[identifier, path]` (latest) or
/// `[identifier, version, path]`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],

	Method:&str,
) -> Result<(String, String, String), String> {

	let Identifier = super::Asset_Identifier::Fn(Arguments, Method)?;

	if let Some(First) = Arguments.first().filter(|First| First.is_object()) {
		return Ok((
			Identifier,

			First
				.get("version")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			First
				.get("path")
				.or_else(|| First.get("assetPath"))
				.or_else(|| First.get("file"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.ok_or_else(|| {
					format!("extensionGallery:{Method} requires an asset path")
				})?
				.to_string(),
		));
	}

	let Path = match Arguments.len() {
		2 => Arguments.get(1).and_then(Value::as_str),

		3 => Arguments.get(2).and_then(Value::as_str),

		_ => None,
	}
	.filter(|Text| !Text.is_empty())
	.ok_or_else(|| format!("extensionGallery:{Method} requires an asset path"))?
	.to_string();

	Ok((
		Identifier,

		match Arguments.len() {
			3 => {
				Arguments
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string()
			},

			_ => String::new(),
		},

		Path,
	))
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
