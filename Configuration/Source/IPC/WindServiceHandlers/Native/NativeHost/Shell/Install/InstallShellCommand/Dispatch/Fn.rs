//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Dispatch::Fn: install shell command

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

	let Target = PathBuf::from(super::super::Contract::CommandDirectory::Const)
		.join(super::super::Contract::CLIName::Const);

	let ExeText = ExePath.to_string_lossy().to_string();

	let Wrapper = super::super::Script::Wrapper_Text::Fn(&ExeText);

	dev_log!(
		"shell-cmd",

		"installShellCommand: {} → {}",

		Target.display(),

		ExePath.display()
	);

	// Remove stale file first (ignore errors - may not exist yet).
	let _ = std::fs::remove_file(&Target);

	match super::super::Write::Write::Fn(&Target, &Wrapper) {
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

				if super::super::Write::Write::Fn(&Stage, &Wrapper).is_ok() {
					let Installed = crate::ProcessManagement::HiddenCommand::Tokio("osascript")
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

use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;
