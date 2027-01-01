//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Relaunch: restarts the process
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: logs the
//!   call and runs `RunTime::Lifecycle::Flow::Update_Restart` through
//!   `RunTime::Lifecycle::Update_Restart::Fn`: quiesce, flush persistence, stop
//!   the process supervisors, release the session scope, then
//!   `AppHandle::restart()`, which exits the process and restarts it with the
//!   same argv.
//! - `MUST NOT` return normally: `restart()` returns `!`, coerced to the
//!   `Result` return type (mechanism: `!` type coercion).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored; argv preservation is Tauri's, not this handler's.
//! - Does not report restart failures.

/// Restarts the process through `RunTime::Lifecycle::Update_Restart`; never
/// returns.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!("lifecycle", "nativeHost:relaunch - restarting process");

	// Ordered update-restart lifecycle: quiesce, flush persistence, stop
	// supervisors, release session scope, then AppHandle::restart() (`!`).
	crate::RunTime::Lifecycle::Update_Restart::Fn(ApplicationHandle).await
}

use serde_json::Value;

use tauri::AppHandle;

use crate::dev_log;
