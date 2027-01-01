//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Quit: exits through the shutdown funnel
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: logs
//!   `nativeHost:quit` and delegates to `Binary::Shutdown::Exit::Fn` with
//!   terminal id `"IPCQuit"` and code `0`, then returns `null`.
//! - `MUST` exit through `Binary::Shutdown::Exit::Fn` (mechanism: direct call).
//!
//! ## Limits
//!
//! - Does not save state itself; `Binary::Shutdown::Exit::Fn` logs the terminal
//!   row and exits, so the `Ok(Value::Null)` return is never observed.
//! - `_Arguments` is ignored.

/// Logs and exits the process through the `"IPCQuit"` terminal row.
///
/// Always exits with code `0`; the return value is never observed.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	_Arguments: Vec<Value>,
) -> Result<Value, String> {
	dev_log!("lifecycle", "nativeHost:quit - exiting cleanly");

	crate::Binary::Shutdown::Exit::Fn(&ApplicationHandle, "IPCQuit", 0);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:Quit",
		),
	)
}

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;
