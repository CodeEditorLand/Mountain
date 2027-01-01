//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::QuitAndInstall: verify, open and quit
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>) ->
//!   Result<Value, String>`: handles wire method `update:quitAndInstall`.
//! - With `AirIntegration` compiled and a healthy Air updates daemon attached
//!   to the runtime environment, selects the cached installer through
//!   `Select_Installer`, hands it to the Air `ApplyUpdate` RPC, requests
//!   `AppHandle::exit(0)` and returns `{ applied: true, quitting: true,
//!   packagePath }`.
//! - Native path: selects the highest-version installer in
//!   `~/.fiddee/cache/updates/`, refuses a non-newer version, verifies and
//!   opens it with the platform opener, requests `AppHandle::exit(0)` and
//!   returns `{ applied: true, quitting: true, packagePath }`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`/`Verify_Installer`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`), a failed verification, a non-newer
//!   version, an Air apply refusal and an opener failure with error strings
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `AppHandle::exit(0)` requests the normal Tauri shutdown path; the handler
//!   does not wait for the installer or observe its exit status.
//! - Verification is cache containment, a non-empty file, an optional `.sha256`
//!   sidecar and the platform code signature through
//!   `Common::Domain::PlatformSignature::Verify::Fn` (Authenticode,
//!   Gatekeeper/pkgutil, or Linux detached `.asc`/`.sig`).
//! - On the Air path the daemon owns the apply step and its shutdown trigger.

/// Verifies and opens the selected cached installer, then requests app exit.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer, verification fails, the Air daemon refuses the
/// apply, or the platform opener rejects it; in those cases the process keeps
/// running.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	RunTime: Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	#[cfg(feature = "AirIntegration")]
	{
		if let Some(mut Client) = super::Shared::Air::Client(&RunTime).await {
			let (Path, Version) =
				super::Shared::Installer::Select_Installer::Fn()?;

			let Version = Version.unwrap_or_else(Current_Version);

			super::Shared::Air::Apply(&mut Client, &Version, &Path).await?;

			ApplicationHandle.exit(0);

			return Ok(json!({
				"applied": true,
				"packagePath": Path.to_string_lossy(),
				"quitting": true,
			}));
		}
	}

	#[cfg(not(feature = "AirIntegration"))]
	let _ = &RunTime;

	let Installer = Open_Installer()?;

	ApplicationHandle.exit(0);

	Ok(json!({
		"applied": true,
		"packagePath": Installer.to_string_lossy(),
		"quitting": true,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
use super::Shared::{
	Contract::Current_Version::Fn as Current_Version,
	Installer::Open_Installer::Fn as Open_Installer,
};
