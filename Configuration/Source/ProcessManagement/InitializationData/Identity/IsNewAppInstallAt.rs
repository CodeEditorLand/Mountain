//! # LibraryMountain::ProcessManagement::InitializationData::Identity::IsNewAppInstallAt: new-install policy
//!
//! ## Contract
//!
//! - `Fn(<AppDataDir>) -> bool`: whether the profile at `AppDataDir` is still a
//!   new app install: `true` while `User/globalStorage/storage.json` does not
//!   exist and `false` once it does.
//! - This owns `IExtensionHostInitData.environment.isNewAppInstall` only. The
//!   extension API `env.isNewAppInstall` surface is a different field: vanilla
//!   computes it from `telemetryInfo.firstSessionDate` (the
//!   `FirstSessionDate::Const` seed), so the `VSCodeAPI/env/isNewAppInstall`
//!   tile is `false` regardless of this marker.
//!
//! ## Limits
//!
//! - Checks only the marker file; it does not read its contents.

/// Whether the profile at `AppDataDir` is still a new app install: `true`
/// while `User/globalStorage/storage.json` does not exist and `false` once it
/// does.
///
/// This owns `IExtensionHostInitData.environment.isNewAppInstall` only. The
/// extension API `env.isNewAppInstall` surface is a different field: vanilla
/// computes it from `telemetryInfo.firstSessionDate` (the
/// `FirstSessionDate::Const` seed), so the `VSCodeAPI/env/isNewAppInstall`
/// tile is `false` regardless of this marker.
pub fn Fn(AppDataDir: &Path) -> bool {
	!super::NewInstallMarker::Fn(AppDataDir).exists()
}

use std::path::Path;
