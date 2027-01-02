//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::MoveItemToTrash: move path to OS trash
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: moves the path in
//!   argument 0 (string, `""` when absent or non-string) to the OS trash -
//!   macOS `osascript`/Finder `delete`, Linux `gio trash` then `trash`, Windows
//!   PowerShell `Shell.Application.NameSpace(0xA).MoveHere` - and returns
//!   whether the command succeeded; unsupported platforms return `false`.
//! - `MUST` pass the path to macOS and Windows scripts through the
//!   `MOVE_TARGET` environment variable, never interpolated into script source.
//! - Refuses an empty path when ... returns `false` without spawning anything
//!   (mechanism: early `if Path.is_empty()` return).
//! - Refuses a missing binary, non-zero exit, or unsupported host when ...
//!   returns `false` (mechanism: `.map(|S| S.success()).unwrap_or(false)` and
//!   `#[cfg]`).
//!
//! ## Limits
//!
//! - Does not verify the item existed or reached the trash.
//! - On Linux the path is passed as an argv element, not an environment
//!   variable, and `trash` is tried only when `gio trash` fails.
//! - Logs the path under the `nativehost` topic; always `Ok`, never `Err`.

/// Moves argument 0 to the OS trash and reports whether the command succeeded.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Path = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Path.is_empty() {
		return Ok(json!(false));
	}

	dev_log!("nativehost", "nativeHost:moveItemToTrash path={}", Path);

	Ok(json!(
		({
			#[cfg(target_os = "macos")]
			{
				// Pass path via env var so it is never interpolated into
				// AppleScript source.
				Hosted::Process::Run::Await(
					&Hosted::Process::Specification::Specification::New("osascript")
						.With_Environment([("MOVE_TARGET", Path.as_str())])
						.With_Arguments([
							"-e",
							"tell application \"Finder\" to delete POSIX file \
						 (system attribute \"MOVE_TARGET\")",
						]),
					&Hosted::Process::Cancellation::New(),
				)
				.await
				.map(|S| S.Success)
				.unwrap_or(false)
			}

			#[cfg(target_os = "linux")]
			{
				let Gio = Hosted::Process::Run::Await(
					&Hosted::Process::Specification::Specification::New("gio")
						.With_Arguments(["trash", Path.as_str()]),
					&Hosted::Process::Cancellation::New(),
				)
				.await
				.map(|S| S.Success)
				.unwrap_or(false);

				if Gio {
					true
				} else {
					Hosted::Process::Run::Await(
						&Hosted::Process::Specification::Specification::New("trash")
							.With_Arguments([Path.as_str()]),
						&Hosted::Process::Cancellation::New(),
					)
					.await
					.map(|S| S.Success)
					.unwrap_or(false)
				}
			}

			#[cfg(target_os = "windows")]
			{
				// Pass path via env var so it is never interpolated into
				// PowerShell source.
				Hosted::Process::Run::Await(
					&Hosted::Process::Specification::Specification::New("powershell.exe")
						.With_Environment([("MOVE_TARGET", Path.as_str())])
						.With_Arguments([
							"-NoProfile",
							"-Command",
							include_str!("TrashItem.ps1").trim(),
						]),
					&Hosted::Process::Cancellation::New(),
				)
				.await
				.map(|S| S.Success)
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
		})
	))
}

use serde_json::{Value, json};
