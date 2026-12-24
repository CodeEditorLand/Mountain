//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionGalleryManifest::Manifest::Fn: Manifest
//!

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// The process-local extension gallery manifest.
pub(super) fn Fn() -> &'static Mutex<Option<Value>> {
	static Store:OnceLock<Mutex<Option<Value>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(None))
}
