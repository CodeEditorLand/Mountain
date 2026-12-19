//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYGetDefaultShell: default shell path
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns the default shell path as a JSON
//!   string.
//! - `MUST` prefer `$SHELL` on Unix, then `/bin/zsh`, `/bin/bash`, `/bin/sh`,
//!   then `/bin/sh`.
//! - `MUST` prefer installed PowerShell 7 on Windows, then stock Windows
//!   PowerShell.
//!
//! ## Limits
//!
//! - Does not verify that `$SHELL` exists or is executable.
//! - On Windows only checks PowerShell 7's presence; stock PowerShell is
//!   returned without a file check.
//! - Never returns `Err`.

use serde_json::{Value, json};

/// Returns the default shell path for the current platform.
pub async fn Fn() -> Result<Value, String> {
	#[cfg(unix)]
	{
		let Shell = std::env::var("SHELL").unwrap_or_else(|_| {
			for Path in &["/bin/zsh", "/bin/bash", "/bin/sh"] {
				if std::path::Path::new(Path).exists() {
					return Path.to_string();
				}
			}

			"/bin/sh".to_string()
		});

		Ok(json!(Shell))
	}

	#[cfg(target_os = "windows")]
	{
		let SystemRoot = std::env::var("SystemRoot")
			.unwrap_or_else(|_| "C:\\Windows".to_string());

		let PwshPath = format!(
			"{}\\PowerShell\\7\\pwsh.exe",
			M!(std::env::var("ProgramFiles") |> Default)
		);

		if std::path::Path::new(&PwshPath).exists() {
			return Ok(json!(PwshPath));
		}

		Ok(json!(format!(
			"{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
			SystemRoot
		)))
	}

	#[cfg(not(any(unix, target_os = "windows")))]
	{
		Ok(json!("/bin/sh"))
	}
}
