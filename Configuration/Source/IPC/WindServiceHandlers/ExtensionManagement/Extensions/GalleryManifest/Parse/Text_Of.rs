//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Text_Of::Fn: Text_Of

/// The text of a string argument, or the empty string for any other shape.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Value:&Value,
) -> String {

	Value.as_str().unwrap_or("").to_string()
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
