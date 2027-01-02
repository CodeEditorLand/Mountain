//! # LibraryMountain::ProcessManagement::InitializationData::Test::IsNewAppInstallAtTracksStorageMarker: `environment.isNewAppInstall` stays true until the storage marker exists, then turns false; the extension API tile is separate
//!
//! ## Contract
//!
//! - Proves `environment.isNewAppInstall` stays true until the storage marker
//!   exists, then turns false; the extension API tile is separate.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// `environment.isNewAppInstall` stays true until the storage marker
/// exists, then turns false; the extension API tile is separate.
#[test]
fn IsNewAppInstallAtTracksStorageMarker() {
	let Root = std::env::temp_dir()
		.join(format!("mountain-new-install-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp root");

	assert!(IsNewAppInstallAt::Fn(&Root), "fresh profile is a new install");

	let Marker = NewInstallMarker::Fn(&Root);

	std::fs::create_dir_all(Marker.parent().expect("marker parent"))
		.expect("marker dir");

	std::fs::write(&Marker, "{}").expect("marker write");

	assert!(!IsNewAppInstallAt::Fn(&Root), "existing storage is not new");

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::ProcessManagement::InitializationData::Identity::{
	IsNewAppInstallAt,
	NewInstallMarker,
};
