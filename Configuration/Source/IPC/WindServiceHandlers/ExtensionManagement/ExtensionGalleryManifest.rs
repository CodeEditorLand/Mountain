//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest: gallery manifest channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `extensionGalleryManifest:setExtensionGalleryManifest(manifest)` by
//!   storing the argument in a process-local `OnceLock<Mutex<Option<Value>>>`
//!   - or, when the argument is absent or `null`, the `extensionsGallery`
//!   object read from the application root's `product.json` - and answering
//!   the stored manifest; unknown `extensionGalleryManifest:*` commands return
//!   `None`.
//! - `MUST` keep the manifest process-local only; nothing is persisted.
//!
//! ## Limits
//!
//! - Does not fetch or validate the manifest against the gallery; the fallback
//!   is the static `extensionsGallery` object in `product.json`.
//! - The channel's declared surface exposes only the setter; there is no getter
//!   here.
//! - A poisoned mutex returns an error naming the command rather than
//!   panicking.

pub mod Manifest;

pub mod Product_Gallery_Manifest;

pub mod Route;

#[cfg(test)]
mod Test {
	#[test]
	fn ExtensionGalleryManifest_Stores_The_Manifest() {
		assert!(
			Route(
				"extensionGalleryManifest:setExtensionGalleryManifest",

				&[json!({ "gallery": "https://example.invalid" })]
			)
			.expect("set arm")
			.is_ok()
		);

		assert_eq!(
			Manifest().lock().unwrap().as_ref().unwrap()["gallery"],

			"https://example.invalid"
		);

		assert!(Route("extensionGalleryManifest:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::{
		Manifest::Fn as Manifest,
		Product_Gallery_Manifest::Fn as Product_Gallery_Manifest,
		Route::Fn as Route,
	};
}
