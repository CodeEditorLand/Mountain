//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardTriggerPaste: native paste trigger
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: on macOS sends
//!   Cmd+V to System Events through `osascript` and returns whether the command
//!   exited successfully; on other hosts returns `false`.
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

/// Sends the native paste shortcut and reports whether `osascript` succeeded.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	#[cfg(target_os = "macos")]
	{
		let Output =
			crate::ProcessManagement::HiddenCommand::Tokio("osascript")
				.args([
					"-e",

					"tell application \"System Events\" to keystroke \"v\" using \
				 command down",
				])
				.output()
				.await;

		match Output {
			Ok(Output) => Ok(json!(Output.status.success())),

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
