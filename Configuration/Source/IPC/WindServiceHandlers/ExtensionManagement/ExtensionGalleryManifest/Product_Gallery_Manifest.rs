//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest::Product_Gallery_Manifest::Fn: Product_Gallery_Manifest

/// The `extensionsGallery` object from the application root's `product.json`
/// (the file the workbench loads as its product configuration; the source copy
/// lives at `Sky/Public/product.json`), read through the one
/// `ExtensionManagement::ProductDocument` owner.
pub(super) fn Fn() -> Option<Value> {

	crate::ExtensionManagement::ProductDocument::Gallery()
}

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
