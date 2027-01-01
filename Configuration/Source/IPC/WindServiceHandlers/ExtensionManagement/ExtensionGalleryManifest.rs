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

	/// The authored product document (the single source of truth for every
	/// build's `product.json`) declares the Open VSX gallery the workbench and
	/// the Mountain gallery client read. Without it the renderer reports
	/// `extensions.hasGallery = false` and `Product_Gallery::Fn` answers
	/// `None`; the gallery root must stay the one owned by
	/// `Common::Probe::Gallery::Service()` (which is projected from this same
	/// document).
	#[test]
	fn product_json_declares_the_open_vsx_gallery() {
		let Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../Sky/Public/product.json");

		let Text =
			std::fs::read_to_string(&Path).expect("product.json is readable");

		let Product:serde_json::Value =
			serde_json::from_str(&Text).expect("product.json parses");

		let Gallery = Product
			.get("extensionsGallery")
			.expect("product.json declares extensionsGallery");

		// The Common probe embeds the same authored document at compile time;
		// every Mountain gallery endpoint is built from these three functions,
		// so the product document and the probe can never drift into two URLs.
		let Service = Common::Probe::Gallery::Service();

		assert!(!Service.is_empty(), "product.json declares a gallery root");

		assert_eq!(
			Gallery.get("serviceUrl").and_then(serde_json::Value::as_str),

			Some(Service)
		);

		assert_eq!(
			Gallery.get("itemUrl").and_then(serde_json::Value::as_str),

			Some(Common::Probe::Gallery::Item_URL())
		);

		assert_eq!(
			Gallery
				.get("resourceUrlTemplate")
				.and_then(serde_json::Value::as_str),

			Some(Common::Probe::Gallery::Resource_URL_Template())
		);

		assert!(
			!Common::Probe::Gallery::Item_URL().is_empty(),

			"product.json declares a gallery item template"
		);

		assert!(
			!Common::Probe::Gallery::Resource_URL_Template().is_empty(),

			"product.json declares a gallery resource template"
		);
	}

	use serde_json::json;

	use super::{
		Manifest::Fn as Manifest,
		Product_Gallery_Manifest::Fn as Product_Gallery_Manifest,
		Route::Fn as Route,
	};
}
