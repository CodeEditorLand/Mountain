//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Version_From_Args::Fn: Version_From_Args

/// The version one download/manifest argument names: a bare string in the
/// second slot or the `version` field of an extension envelope.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],
) -> String {

	match Arguments.get(1) {
		Some(Value::String(Version)) => Version.clone(),

		_ => {
			Arguments
				.first()
				.and_then(|Each| Each.get("version"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},
	}
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
