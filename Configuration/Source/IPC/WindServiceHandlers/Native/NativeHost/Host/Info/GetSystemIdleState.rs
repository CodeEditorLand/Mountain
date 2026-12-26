//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleState: system idle state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns `"idle"` when the platform idle
//!   timer is more than 60 seconds old, `"active"` otherwise, and `"unknown"`
//!   when no idle timer can be read.
//! - macOS uses the minimum of the key-down and left-mouse-down intervals
//!   (`CGEventSourceSecondsSinceLastEventType`); Windows uses the
//!   `GetSystemIdleTime` millisecond probe with the same 60-second threshold;
//!   Linux uses `xprintidle`/`XScreenSaverQueryInfo` and answers `"unknown"`
//!   when neither is available; other hosts answer `"unknown"`.
//! - `State_From_Idle_Ms(Option<u64>) -> &'static str`: pure threshold
//!   (`Some(ms)` with `ms > 60_000` -> `"idle"`, any other `Some` ->
//!   `"active"`, `None` -> `"unknown"`).
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down on macOS; right mouse, scroll
//!   and other input do not reset the interval.
//! - Does not report the idle duration; exactly 60 seconds counts as
//!   `"active"`.
//! - On Windows a failed `GetLastInputInfo` reports `"active"` (idle `0`).
//! - Always `Ok`, never `Err`.

/// Maps an optional idle duration in milliseconds to an idle state.
pub(super) fn State_From_Idle_Ms(Idle:Option<u64>) -> &'static str {
	match Idle {
		Some(Milliseconds) if Milliseconds > 60_000 => "idle",

		Some(_) => "active",

		None => "unknown",
	}
}

/// Returns `"idle"`, `"active"` or `"unknown"` from the platform idle timer.
pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		unsafe extern "C" {
			fn CGEventSourceSecondsSinceLastEventType(
				eventSourceState:i32,

				eventType:u32,
			) -> c_double;
		}

		const kCGEventSourceStateHIDSystemState:i32 = 1;

		let Idle = unsafe {
			let Key = CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				{
					let Eliminated:u32 = 10;

					Eliminated
				},
			);

			Key.min(CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				{
					let Eliminated:u32 = 1;

					Eliminated
				},
			))
		};

		use std::ffi::c_double;

		Ok(json!(if Idle > 60.0 { "idle" } else { "active" }))
	}

	#[cfg(target_os = "windows")]
	{
		let Idle = super::GetSystemIdleTime::Fn()?.as_u64().unwrap_or(0);

		Ok(json!(State_From_Idle_Ms(Some(Idle))))
	}

	#[cfg(target_os = "linux")]
	{
		Ok(json!(State_From_Idle_Ms(super::GetSystemIdleTime::Linux_Idle_Ms())))
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	Ok(json!(State_From_Idle_Ms(None)))
}

#[cfg(test)]
mod Test {
	use super::State_From_Idle_Ms;

	#[test]
	fn Threshold_Is_Strictly_More_Than_60_Seconds() {
		assert_eq!(State_From_Idle_Ms(None), "unknown");

		assert_eq!(State_From_Idle_Ms(Some(0)), "active");

		assert_eq!(State_From_Idle_Ms(Some(60_000)), "active");

		assert_eq!(State_From_Idle_Ms(Some(60_001)), "idle");
	}
}

use serde_json::{Value, json};
