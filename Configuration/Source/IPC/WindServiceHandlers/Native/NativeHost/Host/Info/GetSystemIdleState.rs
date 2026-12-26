//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleState: system idle state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns `"idle"` when the most
//!   recent key-down or left-mouse-down event is more than 60 seconds old,
//!   `"active"` otherwise; on Windows uses the `GetSystemIdleTime` millisecond
//!   probe with the same 60-second threshold; other hosts return `"unknown"`.
//! - `MUST` use the minimum of the key-down and left-mouse-down idle intervals
//!   (mechanism: `Key.min(Mouse)`).
//! - `MUST` return `"unknown"` on hosts other than macOS and Windows
//!   (mechanism: `#[cfg(not(any(target_os = "macos", target_os =
//!   "windows")))]`).
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down; right mouse, scroll and other
//!   input do not reset the interval.
//! - Does not report the idle duration; exactly 60 seconds counts as
//!   `"active"`.
//! - On Windows the interval covers every input device reported by the desktop
//!   session and a failed `GetLastInputInfo` reports `"active"` (idle `0`).
//! - Always `Ok`, never `Err`.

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

		if Idle > 60.0 { Ok(json!("idle")) } else { Ok(json!("active")) }
	}

	#[cfg(target_os = "windows")]
	{
		let Idle = super::GetSystemIdleTime::Fn()?.as_u64().unwrap_or(0);

		if Idle > 60_000 { Ok(json!("idle")) } else { Ok(json!("active")) }
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	Ok(json!("unknown"))
}

use serde_json::{Value, json};
