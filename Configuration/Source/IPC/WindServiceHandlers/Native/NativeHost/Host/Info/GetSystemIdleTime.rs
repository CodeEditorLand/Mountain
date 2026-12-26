//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime: system idle time
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns the idle time in
//!   milliseconds - the minimum of the key-down and left-mouse-down intervals,
//!   truncated to `u64`; other hosts return `0`.
//! - `MUST` use the minimum of the key-down and left-mouse-down idle intervals
//!   (mechanism: `Key.min(Mouse)`).
//! - Refuses non-macOS hosts when ... returns `0` (mechanism:
//!   `#[cfg(not(target_os = "macos"))]`).
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down; right mouse, scroll and other
//!   input do not reset the interval.
//! - Truncates fractional milliseconds.
//! - On non-macOS, `0` is indistinguishable from immediate input.
//! - Always `Ok`, never `Err`.

/// Returns the platform idle time in milliseconds, or `0` off macOS.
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

		Ok(json!((Idle * 1000.0) as u64))
	}

	#[cfg(not(target_os = "macos"))]
	Ok(json!(0))
}

use serde_json::{Value, json};
