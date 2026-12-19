//! # Mountain::IPC::WindServiceHandlers::NativeHost::InstallShellCommand: CLI symlink install
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: symlinks
//!   `/usr/local/bin/land` to the running executable (removing any existing
//!   file at the target first) and returns `true`; on macOS a
//!   `PermissionDenied` symlink error retries through `osascript` with
//!   administrator privileges using `SH_SRC`/`SH_DST` environment variables and
//!   `quoted form of`.
//! - `MUST` pass paths to AppleScript through environment variables, never
//!   interpolated into script source.
//! - `MUST NOT` treat a failed elevation as success.
//! - Refuses `current_exe` failure when ... returns `Err` with
//!   `"installShellCommand: cannot get exe path: ..."` (mechanism:
//!   `map_err(...)?`).
//! - Refuses a non-permission symlink failure when ... returns
//!   `Err("installShellCommand: <error>")` (mechanism: `match` arm).
//! - Refuses `PermissionDenied` when ... returns `Err("installShellCommand:
//!   permission denied and elevation failed")` after the macOS elevation
//!   attempt (mechanism: `match` arm and `Status::success`).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored.
//! - Uses `std::os::unix::fs::symlink` and `/usr/local/bin`, so it is
//!   Unix-only.
//! - Removes whatever exists at `/usr/local/bin/land` (including a regular
//!   file) before linking and does not verify the new link resolves.
//! - Always returns `true` or `Err`, never `false`.
//!
//! Implementation detail: `CLIName` and `SymlinkDirectory` are constants used
//! only by `Fn`.

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;

/// Installed command name (`land`).
const CLIName:&str = "land";

/// Directory the command symlink is written into (`/usr/local/bin`).
const SymlinkDirectory:&str = "/usr/local/bin";

/// Installs the `/usr/local/bin/land` symlink, elevating on macOS if needed.
///
/// # Errors
///
/// Returns `Err` when the executable path cannot be resolved, the symlink
/// fails for a non-permission reason, or the macOS elevation attempt fails.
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
