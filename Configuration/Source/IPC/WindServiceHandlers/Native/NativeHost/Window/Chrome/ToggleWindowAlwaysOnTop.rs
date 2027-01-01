//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::ToggleWindowAlwaysOnTop: flips the flag
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command) -> Result<Value, String>`: logs `command`
//!   and delegates to `HostProbe::Toggle_Always_On_Top::Fn`, which flips the
//!   shared `AlwaysOnTop` flag, applies it to the `main` window and returns the
//!   new value.
//! - `MUST` flip the flag even when the `main` window is missing and return the
//!   new boolean (mechanism: `HostProbe::Toggle_Always_On_Top::Fn`'s `match`
//!   arm and `fetch_xor`).
//!
//! ## Limits
//!
//! - The flag is process-local and not reconciled with the real window state or
//!   with `SetWindowAlwaysOnTop`.

/// Flips the shared always-on-top flag and returns the new value.
///
/// Always returns `Ok` with the new boolean.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Toggle_Always_On_Top::Fn(ApplicationHandle)
}

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;
