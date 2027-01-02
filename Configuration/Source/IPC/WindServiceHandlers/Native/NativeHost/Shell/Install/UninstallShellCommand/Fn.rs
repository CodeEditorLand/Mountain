//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::UninstallShellCommand::Fn::Fn: removes the CLI link
//!
//! ## Contract
//!
//! - `Fn::Fn(_Arguments) -> Result<Value, String>`: removes the installed
//!   `land` CLI wrapper and returns `true`, including when it is already
//!   absent. On Unix it removes `/usr/local/bin/land`; on macOS a
//!   `PermissionDenied` error retries with `osascript` and administrator
//!   privileges, passing the path through `SH_TARGET`. On Windows it removes
//!   `land.cmd` from the per-user shim directory and drops that directory from
//!   the user `Path`.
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
//! - On Windows the `Path` cleanup is best-effort: a PowerShell failure is
//!   logged and the answer is still `true` once the shim is gone.

/// Removes the installed `land` CLI wrapper.
///
/// # Errors
///
/// Returns `Err` when removal fails with a permission error that cannot be
/// elevated, when `osascript` fails to spawn, or on any other removal error.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	#[cfg(target_os = "windows")]
	{
		let Directory = super::super::Windows::Target_Dir();

		let Target = Directory.join(format!("{}.cmd", CLIName));

		dev_log!(
			"shell-cmd",
			"uninstallShellCommand: removing {}",
			Target.display()
		);

		match std::fs::remove_file(&Target) {
			Ok(()) => {
				M!(super::super::Windows::Remove_From_User_Path(&Directory) |> Best_Effort(|Error| dev_log!(
					"shell-cmd",

					"warn: uninstallShellCommand: {}",

					Error
				)));

				dev_log!("shell-cmd", "uninstallShellCommand: removed");

				Ok(Value::Bool(true))
			},

			Err(E) if E.kind() == std::io::ErrorKind::NotFound => {
				let _ =
					super::super::Windows::Remove_From_User_Path(&Directory);

				Ok(Value::Bool(true))
			},

			Err(E) => Err(format!("uninstallShellCommand: {E}")),
		}
	}

	#[cfg(not(target_os = "windows"))]
	{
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
					// Pass path via env var; use AppleScript's `quoted form of`
					// for safe shell quoting - no interpolation into script
					// source.

					if Hosted::Process::Run::Await(
						&Hosted::Process::Specification::Specification::New("osascript")
							.With_Environment([(
								"SH_TARGET",
								Target.to_string_lossy().to_string(),
							)])
							.With_Arguments([
								"-e",
								"do shell script (\"rm -f \" & quoted form of \
								 (system attribute \"SH_TARGET\")) with \
								 administrator privileges",
							]),
						&Hosted::Process::Cancellation::New(),
					)
					.await
					.map_err(|E| {
						format!("uninstallShellCommand: osascript failed: {E}")
					})?
					.Success
					{
						return Ok(Value::Bool(true));
					}
				}

				Err(format!("uninstallShellCommand: permission denied"))
			},

			Err(E) => Err(format!("uninstallShellCommand: {E}")),
		}
	}
}

#[cfg(not(target_os = "windows"))]
use std::path::PathBuf;

use serde_json::Value;

#[cfg(target_os = "windows")]
use super::CLIName::Const as CLIName;
#[cfg(not(target_os = "windows"))]
use super::{
	CLIName::Const as CLIName,
	SymlinkDirectory::Const as SymlinkDirectory,
};
use crate::dev_log;
