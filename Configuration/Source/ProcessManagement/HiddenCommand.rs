//! # LibraryMountain::ProcessManagement::HiddenCommand: console helpers that never open a window
//!
//! ## Contract
//!
//! - `Std(Program) -> std::process::Command` and `Tokio(Program) ->
//!   tokio::process::Command`: create a command for a transient console helper
//!   (`cmd`, `reg`, `tasklist`, `wmic`, `powershell`, `git`, `node`, ...).
//!   On Windows the command is created with `CREATE_NO_WINDOW`
//!   (`0x08000000`) so a GUI Mountain process never opens a visible console or
//!   Windows Terminal window for it. On other platforms these are plain
//!   `Command::new` calls.
//! - `MUST` leave stdio configuration to the caller (mechanism: returns the
//!   unspawned command).
//!
//! ## Limits
//!
//! - Hides the console only; it does not detach the process or capture output.
//! - Interactive terminals and user-visible shells (PTYs, external terminals,
//!   task runners that intentionally open a terminal) should keep their own
//!   spawn path; this helper is for background probes and helpers.
//!
//! Because: Mountain is a GUI process and its startup probes spawn console
//! programs. Without `CREATE_NO_WINDOW`, Windows allocates a fresh visible
//! console for each helper when Mountain itself has no console, which appears
//! to the user as a flood of empty terminal windows.

use std::ffi::OsStr;

/// A `std::process::Command` whose console window is suppressed on Windows.
pub fn Std(Program:impl AsRef<OsStr>) -> std::process::Command {
	let mut Command = std::process::Command::new(Program);

	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;

		const CREATE_NO_WINDOW:u32 = 0x08000000;

		Command.creation_flags(CREATE_NO_WINDOW);
	}

	Command
}

/// A `tokio::process::Command` whose console window is suppressed on Windows.
pub fn Tokio(Program:impl AsRef<OsStr>) -> tokio::process::Command {
	let mut Command = tokio::process::Command::new(Program);

	#[cfg(windows)]
	{
		const CREATE_NO_WINDOW:u32 = 0x08000000;

		Command.creation_flags(CREATE_NO_WINDOW);
	}

	Command
}
