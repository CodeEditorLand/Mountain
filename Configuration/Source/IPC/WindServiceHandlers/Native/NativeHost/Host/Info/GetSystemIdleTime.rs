//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime: system idle time
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: on macOS returns the idle time in
//!   milliseconds - the minimum of the key-down and left-mouse-down intervals,
//!   truncated to `u64`; on Windows returns the system-wide idle time in
//!   milliseconds from `GetLastInputInfo` (`GetTickCount - dwTime`, wrapping);
//!   other hosts return `0`.
//! - `MUST` use the minimum of the key-down and left-mouse-down idle intervals
//!   (mechanism: `Key.min(Mouse)`).
//! - `MUST` return `0` when `GetLastInputInfo` fails (mechanism: `Ok == 0`
//!   early return) and on hosts other than macOS and Windows (mechanism:
//!   `#[cfg(not(any(target_os = "macos", target_os = "windows")))]`).
//!
//! ## Limits
//!
//! - Queries only key-down and left-mouse-down; right mouse, scroll and other
//!   input do not reset the interval.
//! - Truncates fractional milliseconds.
//! - On Windows the interval covers every input device (keyboard, mouse, touch,
//!   pen) reported by the desktop session, not just key/left-mouse.
//! - On hosts other than macOS and Windows, `0` is indistinguishable from
//!   immediate input.
//! - Always `Ok`, never `Err`.

/// Returns the platform idle time in milliseconds, or `0` where unsupported.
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
	{
		#[cfg(target_os = "windows")]
		{
			#[repr(C)]
			struct LastInputInfo {
				cb_size:u32,

				dw_time:u32,
			}

			#[link(name = "user32")]
			unsafe extern "system" {
				fn GetLastInputInfo(plii:*mut LastInputInfo) -> i32;
			}

			#[link(name = "kernel32")]
			unsafe extern "system" {
				fn GetTickCount() -> u32;
			}

			let mut Info = LastInputInfo {
				cb_size:std::mem::size_of::<LastInputInfo>() as u32,

				dw_time:0,
			};

			let Succeeded = unsafe { GetLastInputInfo(&mut Info) };

			if Succeeded == 0 {
				return Ok(json!(0));
			}

			let Idle = unsafe { GetTickCount().wrapping_sub(Info.dw_time) };

			Ok(json!(Idle as u64))
		}

		#[cfg(not(target_os = "windows"))]
		Ok(json!(0))
	}
}

use serde_json::{Value, json};
