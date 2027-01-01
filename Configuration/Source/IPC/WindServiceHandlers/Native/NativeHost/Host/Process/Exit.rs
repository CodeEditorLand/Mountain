//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Exit: nativeHost exit funnel
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Arguments: Vec<Value>) -> Result<Value,
//!   String>`: reads the exit code from argument 0 (`i64`, default `0`),
//!   truncates it to `i32`, logs it and delegates to
//!   `crate::Binary::Shutdown::Exit::Fn` with reason `"IPCNativeHostExit"`.
//! - `MUST` delegate shutdown to `Binary::Shutdown::Exit::Fn` with the literal
//!   reason `"IPCNativeHostExit"`.
//! - Refuses a missing or non-integer argument 0 when ... defaults the code to
//!   `0` (mechanism: `and_then(Value::as_i64).unwrap_or(0)`).
//!
//! ## Limits
//!
//! - Does not validate the code range; the `i64` argument is truncated to
//!   `i32`.
//! - The delegate calls `App.exit` and `std::process::exit`, so the `Ok` return
//!   is not reached in a live process.
//! - Always `Ok`, never `Err`.

/// Exits through the modelled shutdown funnel with the argument-0 exit code.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Code =
		(Arguments).get(0).and_then(::serde_json::Value::as_i64).unwrap_or(0)
			as i32;

	dev_log!("lifecycle", "nativeHost:exit code={}", Code);

	crate::Binary::Shutdown::Exit::Fn(
		&ApplicationHandle,
		"IPCNativeHostExit",
		Code,
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:Exit",
		),
	)
}

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;
