//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::InstallShellCommand: CLI wrapper install
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: writes an
//!   executable POSIX shell wrapper at `/usr/local/bin/land` that `exec`s the
//!   running executable with its arguments (removing any existing file at the
//!   target first) and returns `true`. No symlink: the wrapper is a real file
//!   and stays valid when the app is replaced or moved. On macOS a
//!   `PermissionDenied` write retries through `osascript` with administrator
//!   privileges, installing the same wrapper with `install -m 755` using
//!   `SH_SRC`/`SH_DST` environment variables and `quoted form of`.
//! - `MUST` pass paths to AppleScript through environment variables, never
//!   interpolated into script source.
//! - `MUST NOT` treat a failed elevation as success.
//! - Refuses `current_exe` failure when ... returns `Err` with
//!   `"installShellCommand: cannot get exe path: ..."` (mechanism:
//!   `map_err(...)?`).
//! - Refuses a non-permission write failure when ... returns
//!   `Err("installShellCommand: <error>")` (mechanism: `match` arm).
//! - Refuses `PermissionDenied` when ... returns `Err("installShellCommand:
//!   permission denied and elevation failed")` after the macOS elevation
//!   attempt (mechanism: `match` arm and `Status::success`).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored.
//! - Writes a POSIX shell wrapper under `/usr/local/bin`, so it is Unix-only.
//! - Removes whatever exists at `/usr/local/bin/land` (including a regular
//!   file) before writing and does not verify the wrapper runs.
//! - Always returns `true` or `Err`, never `false`.
//!
//! Implementation detail: `CLIName`, `CommandDirectory`, `Wrapper_Text`,
//! `Shell_Quote` and `Write` are private helpers used only by `Fn`.

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;

/// Installed command name (`land`).
const CLIName:&str = "land";

/// Directory the command wrapper is written into (`/usr/local/bin`).
const CommandDirectory:&str = "/usr/local/bin";

/// Quote one value for a POSIX shell word (single quotes, `'` escaped).
fn Shell_Quote(Value:&str) -> String {

	format!("'{}'", Value.replace('\'', "'\\''"))
}

/// The wrapper script text: `exec` the executable with the caller's arguments.
fn Wrapper_Text(ExePath:&str) -> String {

	format!("#!/bin/sh\nexec {} \"$@\"\n", Shell_Quote(ExePath))
}

/// Write the wrapper as a real executable file.
fn Write(Target:&std::path::Path, Text:&str) -> std::io::Result<()> {

	use std::io::Write as _;

	let mut File = std::fs::File::create(Target)?;

	File.write_all(Text.as_bytes())?;

	drop(File);

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		std::fs::set_permissions(
			Target,

			std::fs::Permissions::from_mode(0o755),
		)?;
	}

	Ok(())
}

/// Installs the `/usr/local/bin/land` wrapper, elevating on macOS if needed.
///
/// # Errors
///
/// Returns `Err` when the executable path cannot be resolved, the write fails
/// for a non-permission reason, or the macOS elevation attempt fails.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	let ExePath = std::env::current_exe().map_err(|E| {
		format!("installShellCommand: cannot get exe path: {E}")
	})?;

	let Target = PathBuf::from(CommandDirectory).join(CLIName);

	let ExeText = ExePath.to_string_lossy().to_string();

	let Wrapper = Wrapper_Text(&ExeText);

	dev_log!(
		"shell-cmd",

		"installShellCommand: {} → {}",

		Target.display(),

		ExePath.display()
	);

	// Remove stale file first (ignore errors - may not exist yet).
	let _ = std::fs::remove_file(&Target);

	match Write(&Target, &Wrapper) {
		Ok(()) => {
			dev_log!("shell-cmd", "installShellCommand: wrapper written");

			Ok(Value::Bool(true))
		},

		Err(E) if E.kind() == std::io::ErrorKind::PermissionDenied => {
			// Retry with osascript-elevated install on macOS.
			#[cfg(target_os = "macos")]
			{
				// Stage the wrapper in a readable temp file, then install it
				// with admin privileges. Pass paths via env vars; use
				// AppleScript's `quoted form of` for safe shell quoting - no
				// interpolation into script source.

				let Stage = std::env::temp_dir()
					.join(format!("land-wrapper-{}.sh", std::process::id()));

				if Write(&Stage, &Wrapper).is_ok() {
					let Installed = tokio::process::Command::new("osascript")
						.env("SH_SRC", Stage.as_os_str())
						.env("SH_DST", Target.as_os_str())
						.args([
							"-e",

							"do shell script (\"install -m 755 \" & quoted form of (system attribute \"SH_SRC\") & \" \" & quoted form of (system attribute \"SH_DST\")) with administrator privileges",
						])
						.status()
						.await
						.map_err(|E| {
							format!("installShellCommand: osascript failed: {E}")
						})?
						.success();

					let _ = std::fs::remove_file(&Stage);

					if Installed {
						dev_log!(
							"shell-cmd",

							"installShellCommand: wrapper written (elevated)"
						);

						return Ok(Value::Bool(true));
					}
				}
			}

			Err(format!(
				"installShellCommand: permission denied and elevation failed"
			))
		},

		Err(E) => Err(format!("installShellCommand: {E}")),
	}
}
