//! # Mountain::IPC::WindServiceHandlers::NativeHost::MoveItemToTrash
//!
//! ## What this is
//!
//! Wire method `nativeHost:moveItemToTrash`: routes deletions to the OS trash
//! bin — macOS Finder via `osascript`, Linux `gio trash` then `trash`, Windows
//! PowerShell `Shell.Application.MoveHere`; paths pass through env vars, never
//! interpolated into script source.
//!
//! ## What it refuses
//!
//! - An empty path or any command failure: `false`.

use serde_json::{Value, json};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Path = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Path.is_empty() {
		return Ok(json!(false));
	}

	dev_log!("nativehost", "nativeHost:moveItemToTrash path={}", Path);

	let Moved = {
		#[cfg(target_os = "macos")]
		{
			// Pass path via env var so it is never interpolated into
			// AppleScript source.
			tokio::process::Command::new("osascript")
				.env("MOVE_TARGET", &Path)
				.args([
					"-e",
					"tell application \"Finder\" to delete POSIX file (system \
					 attribute \"MOVE_TARGET\")",
				])
				.status()
				.await
				.map(|S| S.success())
				.unwrap_or(false)
		}

		#[cfg(target_os = "linux")]
		{
			let Gio = tokio::process::Command::new("gio")
				.args(["trash", &Path])
				.status()
				.await
				.map(|S| S.success())
				.unwrap_or(false);

			if Gio {
				true
			} else {
				tokio::process::Command::new("trash")
					.arg(&Path)
					.status()
					.await
					.map(|S| S.success())
					.unwrap_or(false)
			}
		}

		#[cfg(target_os = "windows")]
		{
			// Pass path via env var so it is never interpolated into PowerShell
			// source.
			tokio::process::Command::new("powershell.exe")
				.env("MOVE_TARGET", &Path)
				.args([
					"-NoProfile",
					"-Command",
					"(new-object -comobject \
					 Shell.Application).NameSpace(0xA).MoveHere($env:\
					 MOVE_TARGET)",
				])
				.status()
				.await
				.map(|S| S.success())
				.unwrap_or(false)
		}

		#[cfg(not(any(
			target_os = "macos",
			target_os = "linux",
			target_os = "windows"
		)))]
		{
			false
		}
	};

	Ok(json!(Moved))
}
