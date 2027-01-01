//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetProfiles: discover terminal profiles
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns VS Code `ITerminalProfile`
//!   objects (`profileName`, `path`, `args`, `env`, `icon`, `isDefault`) for
//!   installed shells.
//! - `MUST` skip non-existent shells and deduplicate paths already added.
//! - `MUST` ignore a missing or unreadable `/etc/shells`.
//! - `MUST` read the Unix shell list, `/etc/shells` path, `/bin/sh` fallback
//!   and Windows profile rows from `Common::Probe::Terminal`, never re-list
//!   them.
//! - On Unix `MUST` mark a profile default when its path equals `$SHELL`
//!   (fallback `UnixShellFallback`); on Windows `MUST` mark only the first
//!   existing shell default.
//!
//! ## Limits
//!
//! - Does not include user-defined profiles, args or env beyond the fixed
//!   lists.
//! - Does not guarantee at least one profile when no known shell exists.
//! - Never returns `Err`.

/// Discovers installed terminal profiles for the current platform.
pub async fn Fn() -> Result<Value, String> {

	let mut Profiles = Vec::new();

	#[cfg(unix)]
	{
		let DefaultShell = Hosted::Environment::Read::String(
			Terminal::Command::ShellVariable::Const,
		)
		.unwrap_or_else(|| {
			Terminal::Unix::UnixShellFallback::Const.to_string()
		});

		for Shell in Terminal::Unix::UnixShells::Const {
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

		match std::fs::read_to_string(Terminal::Unix::ShellsFile::Const) {
			Ok(ShellsFile) => {
				for Line in ShellsFile.lines() {
					let Trimmed = Line.trim();

					if Trimmed.starts_with('/') && !Trimmed.starts_with('#') {
						if !Profiles.iter().any(|P| {
							M!(P |> Key("path") |> Texted) == Some(Trimmed)
						}) && std::path::Path::new(Trimmed).exists()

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
		let mut IsFirstFound = true;

		for Row in Terminal::WindowsRows::WindowsShells::Const {
			let Path = Terminal::WindowsPath::WindowsPath::Fn(Row);

			if std::path::Path::new(&Path).exists() {
				Profiles.push(json!({
					"args": Row.Args,
					"env": {},
					"icon": "terminal",
					"isDefault": IsFirstFound,
					"path": Path,
					"profileName": Row.Name
				}));

				IsFirstFound = false;
			}
		}
	}

	dev_log!("terminal", "[GetProfiles] returning {} profiles", Profiles.len());

	Ok(json!(Profiles))
}

use serde_json::{Value, json};

use Common::Probe::Terminal;

use crate::dev_log;
