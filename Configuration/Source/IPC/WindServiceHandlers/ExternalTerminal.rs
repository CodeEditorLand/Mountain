//! # Mountain::IPC::WindServiceHandlers::ExternalTerminal: default terminal per platform
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `externalTerminal:getDefaultTerminalForPlatforms` with `{ windows, linux,
//!   osx }`; unknown `externalTerminal:*` commands return `None`.
//! - `Defaults_From(ComSpec, Terminal, Has_ITerm) -> Value`: pure mapping used
//!   by `Route` and the inline test: `windows = COMSPEC` (default `cmd.exe`),
//!   `linux = TERMINAL` (default `/usr/bin/x-terminal-emulator`), `osx =
//!   iTerm.app` when iTerm is installed else `Terminal.app`; empty values fall
//!   back to the defaults.
//! - `MUST` probe `COMSPEC`, `TERMINAL` and the shared
//!   `Common::Probe::Terminal::ITermProbes` on every call; the default
//!   commands, bundle names and probe paths come from
//!   `Common::Probe::Terminal`.
//!
//! ## Limits
//!
//! - `osx` names the app bundle (`Terminal.app` / `iTerm.app`), not an absolute
//!   path; callers resolve the bundle location.
//! - Does not validate that the configured terminal exists or is executable.

use serde_json::{Value, json};
use Common::Probe::Terminal;

/// Builds the `{ windows, linux, osx }` defaults from environment probes.
pub fn Defaults_From(
	ComSpec:Option<&str>,

	Terminal:Option<&str>,

	Has_ITerm:bool,
) -> Value {
	let Windows = ComSpec
		.map(str::trim)
		.filter(|Value| !Value.is_empty())
		.unwrap_or(Terminal::DefaultWindowsCommand);

	let Linux = Terminal
		.map(str::trim)
		.filter(|Value| !Value.is_empty())
		.unwrap_or(Terminal::DefaultLinuxCommand);

	let Osx =
		if Has_ITerm { Terminal::ITermApp } else { Terminal::TerminalApp };

	json!({ "linux": Linux, "osx": Osx, "windows": Windows })
}

/// Dispatches one `externalTerminal:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	if Command != "externalTerminal:getDefaultTerminalForPlatforms" {
		return None;
	}

	let ComSpec = std::env::var(Terminal::ComSpecVariable).ok();

	let TerminalCommand = std::env::var(Terminal::TerminalVariable).ok();

	let Has_ITerm = Terminal::ITermProbes
		.iter()
		.any(|Path| std::path::Path::new(Path).exists());

	Some(Ok(Defaults_From(
		ComSpec.as_deref(),
		TerminalCommand.as_deref(),
		Has_ITerm,
	)))
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Defaults_From_Uses_Env_Or_Falls_Back() {
		let Env = Defaults_From(Some("pwsh.exe"), Some("/usr/bin/kitty"), true);

		assert_eq!(Env["windows"], json!("pwsh.exe"));

		assert_eq!(Env["linux"], json!("/usr/bin/kitty"));

		assert_eq!(Env["osx"], json!("iTerm.app"));

		let Defaults = Defaults_From(None, Some("  "), false);

		assert_eq!(Defaults["windows"], json!("cmd.exe"));

		assert_eq!(Defaults["linux"], json!("/usr/bin/x-terminal-emulator"));

		assert_eq!(Defaults["osx"], json!("Terminal.app"));
	}
}
