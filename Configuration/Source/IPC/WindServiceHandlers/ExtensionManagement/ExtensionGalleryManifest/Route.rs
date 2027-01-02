//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest::Route::Fn: dispatches one `extensionGalleryManifest:*` command, or `None` when unknown

/// Dispatches one `extensionGalleryManifest:*` command, or `None` when unknown.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value, String>> {
	match Command {
		"extensionGalleryManifest:setExtensionGalleryManifest" => {
			let Payload = match match Arguments.first() {
				Some(Value::Null) | None => None,

				Some(Other) => Some(Other.clone()),
			} {
				Some(Supplied) => Supplied,

				None => {
					super::Product_Gallery_Manifest::Fn().unwrap_or(Value::Null)
				},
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

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
