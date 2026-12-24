//! # LibraryMountain::IPC::WindServiceHandlers::Native::ExternalTerminal: default terminal per platform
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
//!   `Common::Probe::Terminal::Mac::ITermProbes::Const` on every call; the
//!   default commands, bundle names and probe paths come from
//!   `Common::Probe::Terminal`.
//!
//! ## Limits
//!
//! - `osx` names the app bundle (`Terminal.app` / `iTerm.app`), not an absolute
//!   path; callers resolve the bundle location.
//! - Does not validate that the configured terminal exists or is executable.

pub mod Defaults_From;

pub mod Route;

#[cfg(test)]
mod Test {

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

	use serde_json::json;

	use super::{
		Defaults_From::Fn as Defaults_From,
		Route::Fn as Route,
	};
}
