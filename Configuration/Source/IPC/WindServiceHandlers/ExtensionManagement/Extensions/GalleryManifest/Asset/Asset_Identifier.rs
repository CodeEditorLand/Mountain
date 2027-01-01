//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Asset::Asset_Identifier::Fn: Asset_Identifier

/// The extension identifier an asset request names, or an explicit error.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments: &[Value],

	Method: &str,
) -> Result<String, String> {
	Arguments
		.first()
		.and_then(super::super::Parse::Identifier_From_Value::Fn)
		.ok_or_else(|| {
			format!(
				"extensionGallery:{Method} requires a publisher.name extension \
				 identifier"
			)
		})
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
