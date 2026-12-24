//! # LibraryMountain::ProcessManagement::InitializationData::Test::NewInstallMarkerJoinsGlobalStorageStorageJson: test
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
fn NewInstallMarkerJoinsGlobalStorageStorageJson() {
	let Root = std::env::temp_dir().join(format!(
		"mountain-new-install-marker-{}",
		std::process::id()
	));

	assert_eq!(
		NewInstallMarker::Fn(&Root),
		Root.join(Storage::GlobalStorageDir::Const)
			.join("storage.json")
	);
}

use Common::Profile::Layout::Storage;

use crate::ProcessManagement::InitializationData::Identity::NewInstallMarker;
