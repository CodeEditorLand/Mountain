//! # LibraryMountain::IPC::WindServiceHandlers::Update::ApplyUpdate: open the installer
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method `update:applyUpdate`;
//!   opens the newest file in `~/.fcd/cache/updates/` with the platform opener
//!   and returns `Value::Null`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`) and an opener failure with the formatted
//!   `open::that_detached` error (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not wait for the install or verify the installer; the platform
//!   installer closes the running app.
//! - `Cached_Installer` picks the most recently modified cache file, not the
//!   newest release by version.
//!
//! Because: the opener is detached so the handler can answer `null` before the
//! app is replaced.

use serde_json::Value;

use super::Shared::Open_Installer;

/// Opens the newest cached installer and returns `null`.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the chosen path is
/// outside the cache, or the platform opener rejects it.
pub async fn Fn() -> Result<Value, String> {

	Open_Installer()?;

	Store::Discard::Ack(Store::Discard::Reason::New("Update:ApplyUpdate"))
}
