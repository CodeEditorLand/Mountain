//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::UninstallShellCommand::Fn::Fn: removes the CLI link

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

				if crate::ProcessManagement::HiddenCommand::Tokio("osascript")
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
					})?
					.success()

				{
					return Ok(Value::Bool(true));
				}
			}

			Err(format!("uninstallShellCommand: permission denied"))
		},

		Err(E) => Err(format!("uninstallShellCommand: {E}")),
	}
}

use std::path::PathBuf;

use serde_json::Value;

use super::{
	CLIName::Const as CLIName,
	SymlinkDirectory::Const as SymlinkDirectory,
};

use crate::dev_log;
