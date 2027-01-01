//! # LibraryMountain::ExtensionManagement::ProductDocument: the application product document
//!
//! ## Contract
//!
//! - `Fn() -> Option<Value>`: reads and parses the `product.json` at the
//!   application root (`Shared::Utilities::Path::ApplicationRoot::Get::Fn`)
//!   and returns the document, or `None` when the root is unresolved, the file
//!   is unreadable or the JSON does not parse.
//! - `Gallery() -> Option<Value>`: the `extensionsGallery` object of that
//!   document.
//! - `MUST` be the one reader of the product document: the gallery manifest
//!   channel, the gallery-manifest contract and the extension tips and
//!   recommendation readers call it instead of reading `product.json` again.
//!
//! ## Limits
//!
//! - Reads synchronously on every call (the document is small and changes only
//!   between application versions); no cache is kept, so a profile or test that
//!   rewrites the file sees the new content on the next call.
//! - No schema validation beyond JSON parsing; an absent key stays absent.

/// The parsed `product.json` document at the application root.
pub fn Fn() -> Option<Value> {

	let Root =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()?;

	let Text = std::fs::read_to_string(
		std::path::Path::new(&Root).join("product.json"),
	)
	.ok()?;

	serde_json::from_str(&Text).ok()
}

/// The `extensionsGallery` object of the product document.
pub fn Gallery() -> Option<Value> {

	Fn()?.get("extensionsGallery").cloned()
}

use serde_json::Value;
