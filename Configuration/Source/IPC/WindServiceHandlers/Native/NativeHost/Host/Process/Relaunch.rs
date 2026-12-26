//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Relaunch: restarts the process
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: logs the
//!   call and invokes `AppHandle::restart()`, which exits the process and
//!   restarts it with the same argv.
//! - `MUST NOT` return normally: `restart()` returns `!`, coerced to the
//!   `Result` return type (mechanism: `!` type coercion).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored; argv preservation is Tauri's, not this handler's.
//! - Does not report restart failures.

/// Restarts the process through `AppHandle::restart`; never returns.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!("lifecycle", "nativeHost:relaunch - restarting process");

	// restart() calls std::process::exit internally - return type is `!`
	// which coerces to Result<Value, String>, so no Ok() needed.
	ApplicationHandle.restart()
}

use serde_json::Value;

use tauri::AppHandle;

use crate::dev_log;
