//! # Mountain::IPC::WindServiceHandlers::NativeHost::UninstallShellCommand: removes the CLI link
//!
//! ## Contract
//!
//! - `Fn(_Arguments) -> Result<Value, String>`: removes `/usr/local/bin/land`
//!   and returns `true`, including when the symlink is already absent; on macOS
//!   a `PermissionDenied` error retries with `osascript` and administrator
//!   privileges, passing the path through `SH_TARGET`.
//! - `MUST` pass the target to `osascript` through the environment and quote it
//!   with `quoted form of` (mechanism: `.env("SH_TARGET", ...)` and the
//!   AppleScript expression).
//! - Refuses a permission error that cannot be elevated and any other removal
//!   failure when `Err` carries a formatted message (mechanism: `Result` and
//!   `match` arms).
//!
//! ## Limits
//!
//! - Does not verify that the target is a symlink before removing it.
//! - `_Arguments` is ignored; the CLI name and directory are fixed constants.
//!
//! Implementation detail: `CLIName` and `SymlinkDirectory` are read only by
//! `Fn`.

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;

/// Name of the installed CLI symlink.
const CLIName:&str = "land";

/// Directory holding the installed CLI symlink.
const SymlinkDirectory:&str = "/usr/local/bin";

/// Removes the installed `land` CLI symlink.
///
/// # Errors
///
/// Returns `Err` when removal fails with a permission error that cannot be
/// elevated, when `osascript` fails to spawn, or on any other removal error.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	let Target = PathBuf::from(SymlinkDirectory).join(CLIName);

	dev_log!(
		"shell-cmd",
		"uninstallShellCommand: removing {}",
		Target.display()
	);

	match std::fs::remove_file(&Target) {
		Ok(()) => {
			dev_log!("shell-cmd", "uninstallShellCommand: removed");

			Ok(Value::Bool(true))
		},

		Err(E) if E.kind() == std::io::ErrorKind::NotFound => {
			Ok(Value::Bool(true))
		},

		Err(E) if E.kind() == std::io::ErrorKind::PermissionDenied => {
			#[cfg(target_os = "macos")]
			{
				// Pass path via env var; use AppleScript's `quoted form of` for
				// safe shell quoting - no interpolation into script source.
				let Status = tokio::process::Command::new("osascript")
					.env("SH_TARGET", Target.as_os_str())
					.args([
						"-e",
						"do shell script (\"rm -f \" & quoted form of (system \
						 attribute \"SH_TARGET\")) with administrator \
						 privileges",
					])
					.status()
					.await
					.map_err(|E| {
						format!("uninstallShellCommand: osascript failed: {E}")
					})?;

				if Status.success() {
					return Ok(Value::Bool(true));
				}
			}

			Err(format!("uninstallShellCommand: permission denied"))
		},

		Err(E) => Err(format!("uninstallShellCommand: {E}")),
	}
}
