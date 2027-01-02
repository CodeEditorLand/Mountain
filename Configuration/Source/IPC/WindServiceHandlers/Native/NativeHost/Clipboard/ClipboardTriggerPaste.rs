//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardTriggerPaste: native paste trigger
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: on macOS sends
//!   Cmd+V to System Events through `osascript` and returns whether the command
//!   exited successfully; on Windows synthesises Ctrl+V with `keybd_event`
//!   (Ctrl down, V down, V up, Ctrl up) and returns `true`; on other hosts
//!   returns `false`.
//! - `MUST` answer `false` when `osascript` cannot be spawned or exits non-zero
//!   (mechanism: `match` on `Output` and `status.success()`).
//! - `MUST NOT` claim a paste that was not delivered.
//!
//! ## Limits
//!
//! - `_Arguments` is ignored; the shortcut is always Cmd+V.
//! - Does not check Accessibility permission or wait for the target application
//!   to process the keystroke.
//! - A successful `osascript` exit is treated as delivery; the paste itself is
//!   not observed.
//! - On Windows the keystroke goes to the foreground window; `keybd_event` has
//!   no error return, so `true` means the four input events were dispatched,
//!   not that the target accepted them.

/// Sends the native paste shortcut and reports whether it was dispatched.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		match Hosted::Process::Run::Await(
			&Hosted::Process::Specification::Specification::New("osascript").With_Arguments([
				"-e",
				"tell application \"System Events\" to keystroke \"v\" using \
				 command down",
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Ok(Output) => Ok(json!(Output.Success)),

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(target_os = "windows")]
	{
		#[link(name = "user32")]
		unsafe extern "system" {
			fn keybd_event(
				bVk: u8,

				bScan: u8,

				dwFlags: u32,

				dwExtraInfo: usize,
			);
		}

		const VK_CONTROL: u8 = 0x11;

		const VK_V: u8 = 0x56;

		const KEYEVENTF_KEYUP: u32 = 0x0002;

		unsafe {
			keybd_event(VK_CONTROL, 0, 0, 0);

			keybd_event(VK_V, 0, 0, 0);

			keybd_event(VK_V, 0, KEYEVENTF_KEYUP, 0);

			keybd_event(VK_CONTROL, 0, KEYEVENTF_KEYUP, 0);
		}

		Ok(json!(true))
	}

	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
