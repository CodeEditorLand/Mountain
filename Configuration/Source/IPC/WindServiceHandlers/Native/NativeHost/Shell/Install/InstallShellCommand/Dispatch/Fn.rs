//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Dispatch::Fn: install shell command

/// Installs the `land` CLI wrapper.
///
/// On Unix it writes the POSIX wrapper at `/usr/local/bin/land`, elevating on
/// macOS if needed. On Windows it writes `land.cmd` into the per-user
/// `%LOCALAPPDATA%\Programs\Land\bin` directory and adds that directory to the
/// user `Path` when missing.
///
/// # Errors
///
/// Returns `Err` when the executable path cannot be resolved, the directory or
/// write fails for a non-permission reason, the macOS elevation attempt fails,
/// or the Windows user `Path` update fails.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	let ExePath = std::env::current_exe().map_err(|E| {
		format!("installShellCommand: cannot get exe path: {E}")
	})?;

	#[cfg(target_os = "windows")]
	let Target = super::super::super::Windows::Target_Dir()
		.join(format!("{}.cmd", super::super::Contract::CLIName::Const));

	#[cfg(not(target_os = "windows"))]
	let Target = PathBuf::from(super::super::Contract::CommandDirectory::Const)
		.join(super::super::Contract::CLIName::Const);

	let ExeText = ExePath.to_string_lossy().to_string();

	#[cfg(target_os = "windows")]
	let Wrapper = super::super::super::Windows::Cmd_Wrapper(&ExeText);

	#[cfg(not(target_os = "windows"))]
	let Wrapper = super::super::Script::Wrapper_Text::Fn(&ExeText);

	dev_log!(
		"shell-cmd",
		"installShellCommand: {} → {}",
		Target.display(),
		ExePath.display()
	);

	#[cfg(target_os = "windows")]
	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).map_err(|E| {
			format!(
				"installShellCommand: cannot create {}: {E}",
				Parent.display()
			)
		})?;
	}

	// Remove stale file first (ignore errors - may not exist yet).
	let _ = std::fs::remove_file(&Target);

	match super::super::Write::Write::Fn(&Target, &Wrapper) {
		Ok(()) => {
			#[cfg(target_os = "windows")]
			if let Some(Directory) = Target.parent() {
				super::super::super::Windows::Ensure_On_User_Path(Directory)?;
			}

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
					let Installed = Hosted::Process::Run::Await(
						&Hosted::Process::Specification::Specification::New("osascript")
							.With_Environment([
								(
									"SH_SRC",

									Stage.to_string_lossy().to_string(),
								),

								(
									"SH_DST",

									Target.to_string_lossy().to_string(),
								),
							])
							.With_Arguments([
							"-e",

							"do shell script (\"install -m 755 \" & quoted form of (system attribute \"SH_SRC\") & \" \" & quoted form of (system attribute \"SH_DST\")) with administrator privileges",
						]),

						&Hosted::Process::Cancellation::New(),
					)
						.await
						.map_err(|E| {
							format!("installShellCommand: osascript failed: {E}")
						})?
						.Success;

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

#[cfg(not(target_os = "windows"))]
use std::path::PathBuf;

use serde_json::Value;

use crate::dev_log;
