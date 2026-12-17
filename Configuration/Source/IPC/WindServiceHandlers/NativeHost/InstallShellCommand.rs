//! # Mountain::IPC::WindServiceHandlers::NativeHost::InstallShellCommand
//!
//! ## What this is
//!
//! Wire method `nativeHost:installShellCommand`: symlinks `/usr/local/bin/land`
//! to the running executable (removing a stale link first), mirroring VS Code's
//! "Install 'code' command in PATH"; on macOS `PermissionDenied` retries via
//! `osascript` with administrator privileges (paths via env, shell-quoted).
//! `CLIName` and `SymlinkDirectory` live here because `Fn` alone reads them.
//!
//! ## What it refuses
//!
//! - Exe-path, symlink or elevation failures: formatted error strings.

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;

const CLIName:&str = "land";

const SymlinkDirectory:&str = "/usr/local/bin";

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	let ExePath = std::env::current_exe().map_err(|E| {
		format!("installShellCommand: cannot get exe path: {E}")
	})?;

	let Target = PathBuf::from(SymlinkDirectory).join(CLIName);

	dev_log!(
		"shell-cmd",
		"installShellCommand: {} → {}",
		Target.display(),
		ExePath.display()
	);

	// Remove stale link first (ignore errors - may not exist yet).
	let _ = std::fs::remove_file(&Target);

	match std::os::unix::fs::symlink(&ExePath, &Target) {
		Ok(()) => {
			dev_log!("shell-cmd", "installShellCommand: symlink created");

			Ok(Value::Bool(true))
		},

		Err(E) if E.kind() == std::io::ErrorKind::PermissionDenied => {
			// Retry with osascript-elevated write on macOS.
			#[cfg(target_os = "macos")]
			{
				// Pass paths via env vars; use AppleScript's `quoted form of`
				// for safe shell quoting - no interpolation
				// into script source.
				let Status = tokio::process::Command::new("osascript")
					.env("SH_SRC", ExePath.as_os_str())
					.env("SH_DST", Target.as_os_str())
					.args([
						"-e",
						"do shell script (\"ln -sf \" & quoted form of \
						 (system attribute \"SH_SRC\") & \" \" & quoted form \
						 of (system attribute \"SH_DST\")) with administrator \
						 privileges",
					])
					.status()
					.await
					.map_err(|E| {
						format!("installShellCommand: osascript failed: {E}")
					})?;

				if Status.success() {
					dev_log!(
						"shell-cmd",
						"installShellCommand: symlink created (elevated)"
					);

					return Ok(Value::Bool(true));
				}
			}

			Err(format!(
				"installShellCommand: permission denied and elevation failed"
			))
		},

		Err(E) => Err(format!("installShellCommand: {E}")),
	}
}
