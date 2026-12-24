//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest::Route::Fn: Route
//!

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// Dispatches one `extensionGalleryManifest:*` command, or `None` when unknown.
pub fn Fn(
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

				None => super::Product_Gallery_Manifest::Fn().unwrap_or(Value::Null),
			};

			match super::Manifest::Fn().lock() {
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
