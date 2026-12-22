//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionGalleryManifest: gallery manifest channel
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

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// The process-local extension gallery manifest.
fn Manifest() -> &'static Mutex<Option<Value>> {

	static Store:OnceLock<Mutex<Option<Value>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(None))
}

/// The `extensionsGallery` object from the application root's `product.json`
/// (the file the workbench loads as its product configuration; the source copy
/// lives at `Sky/Public/product.json`).
fn Product_Gallery_Manifest() -> Option<Value> {

	let Root =
		crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get::Fn()?;

	let Text = std::fs::read_to_string(
		std::path::Path::new(&Root).join("product.json"),
	)
	.ok()?;

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	Parsed.get("extensionsGallery").cloned()
}

/// Dispatches one `extensionGalleryManifest:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"extensionGalleryManifest:setExtensionGalleryManifest" => {
			let Provided = match Arguments.first() {
				Some(Value::Null) | None => None,

				Some(Other) => Some(Other.clone()),
			};

			let Payload = match Provided {
				Some(Supplied) => Supplied,

				None => Product_Gallery_Manifest().unwrap_or(Value::Null),
			};

			match Manifest().lock() {
				Ok(mut Slot) => {
					*Slot = Some(Payload.clone());

					Some(Ok(Payload))
				},

				Err(_) => {
					Some(Err(
						"extensionGalleryManifest: manifest store poisoned"
							.to_string(),
					))
				},
			}
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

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
}
