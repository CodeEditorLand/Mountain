//! # Mountain::IPC::WindServiceHandlers::NativeHost::UninstallShellCommand
//!
//! ## What this is
//!
//! Wire method `nativeHost:uninstallShellCommand`: removes the `land` symlink
//! from `/usr/local/bin`, mirroring VS Code's "Uninstall 'code' command from
//! PATH"; on macOS `PermissionDenied` retries via `osascript` with
//! administrator privileges (path passed through env, shell-quoted). `CLIName`
//! and `SymlinkDirectory` live here because `Fn` alone reads them.
//!
//! ## What it refuses
//!
//! - A missing symlink: `true`; denied without macOS elevation or other
//!   failures: formatted error strings.

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;

const CLIName:&str = "land";

const SymlinkDirectory:&str = "/usr/local/bin";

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
