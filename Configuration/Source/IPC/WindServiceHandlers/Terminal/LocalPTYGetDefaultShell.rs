//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYGetDefaultShell
//!
//! ## What this is
//!
//! Picks the system default shell: Unix `$SHELL` then `/bin/{zsh,bash,sh}`;
//! Windows PowerShell 7 if installed, else stock Windows PowerShell; used by
//! Wind's "Open Default Terminal" command and unparented shell spawns.
//!
//! ## What it refuses
//!
//! - Nothing at this level: falls back to `/bin/sh` (Unix) or the stock
//!   PowerShell path (Windows).

use serde_json::{Value, json};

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
