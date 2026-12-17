//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetSystemIdleState
//!
//! ## What this is
//!
//! Wire method `nativeHost:getSystemIdleState`: on macOS queries CGEventSource
//! for the last key/mouse event and returns `"idle"` when inactive over 60 s,
//! `"active"` otherwise.
//!
//! ## What it refuses
//!
//! - Non-macOS hosts: `"unknown"`.

use serde_json::{Value, json};

pub fn Fn() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		use std::ffi::c_double;

		unsafe extern "C" {
			fn CGEventSourceSecondsSinceLastEventType(
				eventSourceState:i32,

				eventType:u32,
			) -> c_double;
		}

		const kCGEventSourceStateHIDSystemState:i32 = 1;

		const kCGEventKeyDown:u32 = 10;

		const kCGEventLeftMouseDown:u32 = 1;

		let Idle = unsafe {
			let Key = CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				kCGEventKeyDown,
			);

			let Mouse = CGEventSourceSecondsSinceLastEventType(
				kCGEventSourceStateHIDSystemState,
				kCGEventLeftMouseDown,
			);

			Key.min(Mouse)
		};

		if Idle > 60.0 { Ok(json!("idle")) } else { Ok(json!("active")) }
	}

	#[cfg(not(target_os = "macos"))]
	Ok(json!("unknown"))
}
