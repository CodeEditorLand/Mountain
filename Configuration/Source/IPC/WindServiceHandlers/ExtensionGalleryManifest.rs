//! # Mountain::IPC::WindServiceHandlers::ExtensionGalleryManifest: gallery manifest channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `extensionGalleryManifest:setExtensionGalleryManifest(manifest)` by
//!   storing the argument (or `null` when absent) in a process-local
//!   `OnceLock<Mutex<Option<Value>>>` and acking
//!   `ExtensionGalleryManifest:Set`; unknown `extensionGalleryManifest:*`
//!   commands return `None`.
//! - `MUST` keep the manifest process-local only; nothing is persisted.
//!
//! ## Limits
//!
//! - Does not fetch, validate or resolve the manifest against the gallery.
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

/// Dispatches one `extensionGalleryManifest:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"extensionGalleryManifest:setExtensionGalleryManifest" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			match Manifest().lock() {
				Ok(mut Slot) => {
					*Slot = Some(Payload);

					Some(Store::Discard::Ack(Store::Discard::Reason::New(
						"ExtensionGalleryManifest:Set",
					)))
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
