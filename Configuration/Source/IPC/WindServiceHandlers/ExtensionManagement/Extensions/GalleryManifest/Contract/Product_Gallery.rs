//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Contract::Product_Gallery::Fn: Product_Gallery

/// The `extensionsGallery` object from the application root's `product.json`,
/// read through the one `ExtensionManagement::ProductDocument` owner.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn()

-> Option<Value> {

	crate::ExtensionManagement::ProductDocument::Gallery()
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
