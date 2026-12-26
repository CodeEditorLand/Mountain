//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Target_Platform_From_Args::Fn: Target_Platform_From_Args

/// The requested target platform from the first envelope/options object that
/// names one, else a bare third argument.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],
) -> String {

	for Each in Arguments {
		if let Some(Text) = Each
			.get("properties")
			.and_then(|Properties| Properties.get("targetPlatform"))
			.or_else(|| Each.get("targetPlatform"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())

		{
			return Text.to_string();
		}
	}

	Arguments.get(2).and_then(Value::as_str).unwrap_or("").to_string()
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
