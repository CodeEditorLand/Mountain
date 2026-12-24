//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest::Product_Gallery_Manifest::Fn: Product_Gallery_Manifest
//!

/// The `extensionsGallery` object from the application root's `product.json`
/// (the file the workbench loads as its product configuration; the source copy
/// lives at `Sky/Public/product.json`).
pub(super) fn Fn() -> Option<Value> {
	let Root =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()?;

	let Text = std::fs::read_to_string(
		std::path::Path::new(&Root).join("product.json"),
	)
	.ok()?;

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	Parsed.get("extensionsGallery").cloned()
}

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
