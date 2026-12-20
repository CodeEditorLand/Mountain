//! # Mountain::IPC::WindServiceHandlers::Update::QuitAndInstall: installer hand-off
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:quitAndInstall`; opens the newest file in `~/.fcd/cache/updates/`
//!   with the platform opener and returns `Value::Null`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`) and an opener failure with the formatted
//!   `open::that_detached` error (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not quit the process itself; the platform installer is expected to
//!   close the running app.
//! - Does not verify the installer; it performs the same hand-off as
//!   `ApplyUpdate`.

use serde_json::Value;

use super::Shared::{Cache_Directory, Cached_Installer, Is_Cached};

/// Opens the newest cached installer and returns `null`.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the chosen path is
/// outside the cache, or the platform opener rejects it.
pub async fn Fn() -> Result<Value, String> {

	let Installer = Cached_Installer().ok_or_else(|| {
		format!(
			"update: no downloaded installer in {}",

			Cache_Directory().display()
		)
	})?;

	if !Is_Cached(&Installer) {
		return Err(format!(
			"update: {} is outside the update cache",

			Installer.display()
		));
	}

	open::that_detached(&Installer).map_err(|Error| {
		format!("update: opening {} failed: {Error}", Installer.display())
	})?;

	Store::Discard::Ack(Store::Discard::Reason::New("Update:QuitAndInstall"))
}
