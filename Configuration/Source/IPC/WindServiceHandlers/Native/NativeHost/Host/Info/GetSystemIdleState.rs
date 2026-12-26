//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleState: system idle state
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns `"idle"` when the most
//!   recent key-down or left-mouse-down event is more than 60 seconds old,
//!   `"active"` otherwise; other hosts return `"unknown"`.
//! - `MUST` use the minimum of the key-down and left-mouse-down idle intervals
//!   (mechanism: `Key.min(Mouse)`).
//! - Refuses non-macOS hosts when ... returns `"unknown"` (mechanism:
//!   `#[cfg(not(target_os = "macos"))]`).
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down; right mouse, scroll and other
//!   input do not reset the interval.
//! - Does not report the idle duration; exactly 60 seconds counts as
//!   `"active"`.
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

	#[cfg(not(target_os = "macos"))]
	Ok(json!("unknown"))
}

use serde_json::{Value, json};
