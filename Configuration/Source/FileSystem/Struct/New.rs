//! # LibraryMountain::FileSystem::Struct::New: provider constructor

use tauri::AppHandle;

impl super::Struct {
	/// Creates the provider around the Tauri app handle.
	pub fn New(AppicationHandle:AppHandle) -> Self { Self { AppicationHandle } }
}
