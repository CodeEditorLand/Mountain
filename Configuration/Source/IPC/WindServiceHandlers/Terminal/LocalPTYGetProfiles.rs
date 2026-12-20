//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYGetProfiles: discover terminal profiles
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns VS Code `ITerminalProfile`
//!   objects (`profileName`, `path`, `args`, `env`, `icon`, `isDefault`) for
//!   installed shells.
//! - `MUST` skip non-existent shells and deduplicate paths already added.
//! - `MUST` ignore a missing or unreadable `/etc/shells`.
//! - On Unix `MUST` mark a profile default when its path equals `$SHELL`
//!   (fallback `/bin/sh`); on Windows `MUST` mark only the first existing shell
//!   default.
//!
//! ## Limits
//!
//! - Does not include user-defined profiles, args or env beyond the fixed
//!   lists.
//! - Does not guarantee at least one profile when no known shell exists.
//! - Never returns `Err`.

use serde_json::{Value, json};

use crate::dev_log;

/// Discovers installed terminal profiles for the current platform.
pub async fn Fn() -> Result<Value, String> {
	let mut Profiles = Vec::new();

	#[cfg(unix)]
	{
		let DefaultShell =
			std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());

		let UnixShells = [
			"/bin/zsh",
			"/bin/bash",
			"/bin/sh",
			"/usr/bin/zsh",
			"/usr/bin/bash",
			"/usr/bin/fish",
			"/usr/local/bin/fish",
			"/usr/local/bin/zsh",
			"/usr/local/bin/bash",
			"/bin/dash",
			"/usr/bin/ksh",
			"/usr/bin/tcsh",
			"/bin/csh",
			"/usr/bin/pwsh",
			"/usr/local/bin/pwsh",
		];

		for Shell in &UnixShells {
			if std::path::Path::new(Shell).exists() {
				let Name = std::path::Path::new(Shell)
					.file_name()
					.and_then(|N| N.to_str())
					.unwrap_or("shell");

				Profiles.push(json!({
					"args": [],
					"env": {},
					"icon": "terminal",
					"isDefault": *Shell == DefaultShell.as_str(),
					"path": Shell,
					"profileName": Name
				}));
			}
		}

		match std::fs::read_to_string("/etc/shells") {
			Ok(ShellsFile) => {
				for Line in ShellsFile.lines() {
					let Trimmed = Line.trim();

					if Trimmed.starts_with('/') && !Trimmed.starts_with('#') {
						let AlreadyAdded = Profiles.iter().any(|P| {
							M!(P |> Key("path") |> Texted) == Some(Trimmed)
						});

						if !AlreadyAdded
							&& std::path::Path::new(Trimmed).exists()
						{
							let Name = std::path::Path::new(Trimmed)
								.file_name()
								.and_then(|N| N.to_str())
								.unwrap_or("shell");

							Profiles.push(json!({
								"args": [],
								"env": {},
								"icon": "terminal",
								"isDefault": Trimmed == DefaultShell.as_str(),
								"path": Trimmed,
								"profileName": Name
							}));
						}
					}
				}
			},

			Err(_) => {},
		}
	}

	#[cfg(target_os = "windows")]
	{
		let SystemRoot = std::env::var("SystemRoot")
			.unwrap_or_else(|_| "C:\\Windows".to_string());

		let ProgramFiles = std::env::var("ProgramFiles")
			.unwrap_or_else(|_| "C:\\Program Files".to_string());

		let LocalAppData = std::env::var("LOCALAPPDATA")
			.unwrap_or_else(|_| "C:\\Users\\User\\AppData\\Local".to_string());

		let WindowsShells:Vec<(&str, String, Vec<&str>)> = vec![
			(
				"PowerShell",
				format!(
					"{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
					SystemRoot
				),
				vec!["-NoLogo"],
			),
			(
				"PowerShell 7",
				format!("{}\\PowerShell\\7\\pwsh.exe", ProgramFiles),
				vec!["-NoLogo"],
			),
			(
				"Command Prompt",
				format!("{}\\System32\\cmd.exe", SystemRoot),
				vec![],
			),
			(
				"Git Bash",
				format!("{}\\Git\\bin\\bash.exe", ProgramFiles),
				vec!["--login", "-i"],
			),
			(
				"Git Bash (User)",
				format!("{}\\Programs\\Git\\bin\\bash.exe", LocalAppData),
				vec!["--login", "-i"],
			),
			("WSL", format!("{}\\System32\\wsl.exe", SystemRoot), vec![]),
			(
				"MSYS2",
				"C:\\msys64\\usr\\bin\\bash.exe".to_string(),
				vec!["--login", "-i"],
			),
			(
				"Cygwin",
				"C:\\cygwin64\\bin\\bash.exe".to_string(),
				vec!["--login", "-i"],
			),
		];

		let mut IsFirstFound = true;

		for (Name, Path, Args) in &WindowsShells {
			if std::path::Path::new(Path).exists() {
				Profiles.push(json!({
					"args": Args,
					"env": {},
					"icon": "terminal",
					"isDefault": IsFirstFound,
					"path": Path,
					"profileName": Name
				}));

				IsFirstFound = false;
			}
		}
	}

	dev_log!("terminal", "[GetProfiles] returning {} profiles", Profiles.len());

	Ok(json!(Profiles))
}
