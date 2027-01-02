//! # LibraryMountain::ProcessManagement::InitializationData::Test::NewInstallMarkerJoinsGlobalStorageStorageJSON: the marker is the profile's `User/globalStorage/storage.json` path
//!
//! ## Contract
//!
//! - Proves the marker is the profile's `User/globalStorage/storage.json` path.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// The marker is the profile's `User/globalStorage/storage.json` path.
#[test]
fn NewInstallMarkerJoinsGlobalStorageStorageJSON() {
	let Root = std::env::temp_dir()
		.join(format!("mountain-new-install-marker-{}", std::process::id()));

	assert_eq!(
		NewInstallMarker::Fn(&Root),
		Root.join(Storage::InstallMarkerFile::Const)
	);
}

use Common::Profile::Layout::Storage;

use crate::ProcessManagement::InitializationData::Identity::NewInstallMarker;
