//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Lifecycle::LifecycleRequestShutdown: request shutdown through the exit funnel
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> Result<Value, String>`: handles wire method
//!   `lifecycle:requestShutdown`; calls `Binary::Shutdown::Exit::Fn` with id
//!   `"LifecycleShutdown"` and exit code `0`.
//! - `MUST` exit the process through the shared funnel; the `Ok(Value::Null)`
//!   return is unreachable in practice (mechanism: `App.exit` and
//!   `std::process::exit`).
//!
//! ## Limits
//!
//! - Does not await pending work or run shutdown hooks beyond the exit funnel's
//!   log line.
//! - The exit code is fixed at `0`; no caller-supplied code or reason is
//!   accepted.

/// Exits the application with code `0` under the `LifecycleShutdown` id.
///
/// # Errors
///
/// Never returns `Err`; the process exits before the `Ok` value is observed.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	crate::Binary::Shutdown::Exit::Fn(
		&ApplicationHandle,

		"LifecycleShutdown",

		0,
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:LifecycleRequestShutdown",
		),
	)
}

use serde_json::Value;

use tauri::AppHandle;
