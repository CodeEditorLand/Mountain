//! # LibraryMountain::ProcessManagement::InitializationData::Identity::NewInstallMarker: new-install storage marker
//!
//! ## Contract
//!
//! - `Fn(<AppDataDir>) -> PathBuf`: the app-data-relative marker whose
//!   existence ends the `environment.isNewAppInstall` new-install state:
//!   `User/globalStorage/storage.json`.
//!
//! ## Limits
//!
//! - Builds the path only; does not check existence.

use std::path::{Path, PathBuf};

use Common::Profile::Layout::Storage;

/// The app-data-relative marker whose existence ends the
/// `environment.isNewAppInstall` new-install state:
/// `User/globalStorage/storage.json`.
pub fn Fn(AppDataDir:&Path) -> PathBuf {
	AppDataDir
		.join(Storage::GlobalStorageDir::Const)
		.join("storage.json")
}
