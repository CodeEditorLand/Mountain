//! # LibraryMountain::FileSystem::Struct::New: provider constructor

impl super::MountainFileSystem {
	/// Creates the provider around the Tauri app handle.
	pub fn New(AppicationHandle: AppHandle) -> Self {
		Self { AppicationHandle }
	}
}

use tauri::AppHandle;
