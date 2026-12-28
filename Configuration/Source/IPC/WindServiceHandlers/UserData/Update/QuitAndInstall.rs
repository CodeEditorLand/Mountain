//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::QuitAndInstall: verify, open and quit
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle) -> Result<Value, String>`: handles wire
//!   method `update:quitAndInstall`; selects the highest-version installer in
//!   `~/.fiddee/cache/updates/`, refuses a non-newer version, verifies and
//!   opens it with the platform opener, requests `AppHandle::exit(0)` and
//!   returns `{ applied: true, quitting: true, packagePath }`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`/`Verify_Installer`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`), a failed verification, a non-newer
//!   version and an opener failure with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `AppHandle::exit(0)` requests the normal Tauri shutdown path; the handler
//!   does not wait for the installer or observe its exit status.
//! - Verification is cache containment, a non-empty file and an optional
//!   `.sha256` sidecar, not the platform's own signature (the release feed
//!   carries no manifest checksum or signature).

/// Verifies and opens the selected cached installer, then requests app exit.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer, verification fails, or the platform opener rejects
/// it; in those cases the process keeps running.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	let Installer = Open_Installer()?;

	ApplicationHandle.exit(0);

	Ok(json!({
		"applied": true,
		"packagePath": Installer.to_string_lossy(),
		"quitting": true,
	}))
}

use serde_json::{Value, json};

use tauri::AppHandle;

use super::Shared::Installer::Open_Installer::Fn as Open_Installer;
