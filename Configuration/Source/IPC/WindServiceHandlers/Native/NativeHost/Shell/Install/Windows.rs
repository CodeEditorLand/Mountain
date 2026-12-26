//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::Windows: Windows CLI shim helpers
//!
//! ## Contract
//!
//! - `Target_Dir() -> PathBuf`: the per-user shim directory
//!   `%LOCALAPPDATA%\Programs\Land\bin` (falling back to
//!   `%USERPROFILE%\AppData\Local\Programs\Land\bin` or the temp directory).
//! - `Cmd_Wrapper(ExePath) -> String`: `@echo off` batch shim that runs the
//!   quoted executable with `%*`; `%` in the path is escaped as `%%`.
//! - `Ensure_On_User_Path(Directory) -> Result<(), String>`: appends the
//!   directory to the user `Path` through PowerShell when it is missing.
//! - `Remove_From_User_Path(Directory) -> Result<(), String>`: removes the
//!   directory from the user `Path`.
//!
//! ## Limits
//!
//! - Modifies only the per-user `HKCU\Environment` `Path` value; already-open
//!   shells keep their old `PATH` until restarted.
//! - Uses `powershell.exe` for the environment update; a missing PowerShell or
//!   non-zero exit is `Err`.

use std::path::{Path, PathBuf};

/// Per-user directory that holds the `land.cmd` shim.
pub(super) fn Target_Dir() -> PathBuf {
	if let Some(Base) = std::env::var_os("LOCALAPPDATA") {
		return PathBuf::from(Base).join("Programs").join("Land").join("bin");
	}

	if let Some(Home) = std::env::var_os("USERPROFILE") {
		return PathBuf::from(Home)
			.join("AppData")
			.join("Local")
			.join("Programs")
			.join("Land")
			.join("bin");
	}

	std::env::temp_dir().join("Land").join("bin")
}

/// Batch shim text that forwards every argument to the executable.
pub(super) fn Cmd_Wrapper(ExePath:&str) -> String {
	let Escaped = ExePath.replace('%', "%%");

	format!("@echo off\r\n\"{}\" %*\r\n", Escaped)
}

/// Appends `Directory` to the user `Path` when it is not already present.
pub(super) fn Ensure_On_User_Path(Directory:&Path) -> Result<(), String> {
	let Script = "$d=$env:LAND_BIN; $p=[Environment]::GetEnvironmentVariable('Path','User'); $items=@(); if($p){$items=@($p -split ';' | Where-Object { $_ -ne '' })}; if($items -notcontains $d){[Environment]::SetEnvironmentVariable('Path', (($items + $d) -join ';'), 'User')}";

	Run_PowerShell(Script, Directory)
}

/// Removes `Directory` from the user `Path` when present.
pub(super) fn Remove_From_User_Path(Directory:&Path) -> Result<(), String> {
	let Script = "$d=$env:LAND_BIN; $p=[Environment]::GetEnvironmentVariable('Path','User'); if($p){$items=@($p -split ';' | Where-Object { $_ -ne '' -and $_ -ne $d }); [Environment]::SetEnvironmentVariable('Path', ($items -join ';'), 'User')}";

	Run_PowerShell(Script, Directory)
}

fn Run_PowerShell(Script:&str, Directory:&Path) -> Result<(), String> {
	let Output = crate::ProcessManagement::HiddenCommand::Std("powershell")
		.args(["-NoProfile", "-NonInteractive", "-Command", Script])
		.env("LAND_BIN", Directory.as_os_str())
		.output()
		.map_err(|Error| {
			format!("installShellCommand: powershell failed: {Error}")
		})?;

	if Output.status.success() {
		Ok(())
	} else {
		Err(format!(
			"installShellCommand: powershell exited {}: {}",
			Output.status,
			String::from_utf8_lossy(&Output.stderr).trim()
		))
	}
}

#[cfg(test)]
mod Test {
	use super::Cmd_Wrapper;

	#[test]
	fn Cmd_Wrapper_Quotes_Exe_And_Forwards_Arguments() {
		let Wrapper = Cmd_Wrapper("C:\\Program Files\\Land\\Mountain.exe");

		assert!(Wrapper.starts_with("@echo off\r\n"));

		assert!(
			Wrapper.contains("\"C:\\Program Files\\Land\\Mountain.exe\" %*")
		);

		assert!(Wrapper.ends_with("\r\n"));
	}

	#[test]
	fn Cmd_Wrapper_Escapes_Percent_Signs() {
		let Wrapper = Cmd_Wrapper("C:\\100%\\Land.exe");

		assert!(Wrapper.contains("\"C:\\100%%\\Land.exe\" %*"));
	}
}
