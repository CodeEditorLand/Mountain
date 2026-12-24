//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Contract::Product_Gallery::Fn: Product_Gallery
//!

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;

/// The `extensionsGallery` object from the application root's `product.json`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn() -> Option<Value> {
	let Root =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()?;

	let Text = std::fs::read_to_string(
		std::path::Path::new(&Root).join("product.json"),
	)
	.ok()?;

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	Parsed.get("extensionsGallery").cloned()
}
