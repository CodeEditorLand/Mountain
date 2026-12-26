//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Launch::Begin: leaf

/// Spawn the interactive-shell probe without waiting on it. Returns
/// `None` when the probe is unnecessary (TTY launch) or the spawn
/// itself fails. The deadline is anchored at spawn time, so any boot
/// work the caller performs before `Finish()` counts toward the
/// shell's budget instead of extending it.
pub fn Fn() -> Option<Probe> {
	// TTY = launched from terminal = already has the user's shell env.
	if IsTTY() {
		return None;
	}

	let Shell = std::env::var("SHELL")
		.ok()
		.filter(|Value| !Value.trim().is_empty())
		.or_else(DefaultShell);

	let Some(Shell) = Shell else {
		return None;
	};

	// `-i` (interactive) loads `~/.zshrc` / `~/.bashrc` where users
	// typically extend PATH. `-l` (login) loads `~/.zprofile` /
	// `~/.bash_profile` where Homebrew, NVM, and similar set their
	// roots. `-c env` prints every var the shell knows.

	match crate::ProcessManagement::HiddenCommand::Std(&Shell)
		.args(["-ilc", "env"])
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::piped())
		.stderr(std::process::Stdio::null())
		.spawn()
	{
		// Hard cap so a misbehaving rc-file (network call in `.zshrc`,
		// blocking `read`) doesn't stall boot. 800 ms from spawn keeps
		// the worst-case main-thread stall under one frame of perceived
		// launch delay; the merge must stay on the single-threaded boot
		// path because `set_var` is unsound once Tokio workers exist.
		Ok(Child) => {
			Some(Probe {
				Child,
				Deadline:std::time::Instant::now() + Duration::from_millis(800),
			})
		},

		Err(_) => None,
	}
}

use std::time::Duration;

use super::{
	super::{Environment::IsTTY::Fn as IsTTY, State::Probe::Struct as Probe},
	DefaultShell::Fn as DefaultShell,
};
