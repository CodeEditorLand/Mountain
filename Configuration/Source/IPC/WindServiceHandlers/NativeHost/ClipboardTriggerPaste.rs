//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardTriggerPaste
//!
//! ## What this is
//!
//! Wire method `nativeHost:triggerPaste`: on macOS sends the native paste
//! shortcut (Cmd+V) to the frontmost application through `osascript` and
//! answers whether the keystroke was delivered; elsewhere answers `false`.
//!
//! ## Why it exists
//!
//! The command always answered `false`, so the workbench's "paste" menu item
//! did nothing on macOS. Delivering the system shortcut is the whole of what
//! a native paste trigger does.
//!
//! ## What it refuses
//!
//! - A failed `osascript` run (no Accessibility permission, missing binary):
//!   answers `false`, never a claimed paste.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Output = tokio::process::Command::new("osascript")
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
