//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Launch::Begin: spawn the interactive-shell probe without waiting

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

	let Some(Shell) = Hosted::Environment::Read::String("SHELL")
		.filter(|Value| !Value.trim().is_empty())
		.or_else(DefaultShell)
	else {
		return None;
	};

	// `-i` (interactive) loads `~/.zshrc` / `~/.bashrc` where users
	// typically extend PATH. `-l` (login) loads `~/.zprofile` /
	// `~/.bash_profile` where Homebrew, NVM, and similar set their
	// roots. `-c env` prints every var the shell knows.

	match Hosted::Process::Spawn::Live(
		&Hosted::Process::Specification::Specification::New(Shell.as_str())
			.With_Arguments(["-ilc", "env"])
			.With_Stdin(Hosted::Process::Stdin::Stdin::Null)
			.With_Stdout(Hosted::Process::Output::Output::Capture)
			.With_Stderr(Hosted::Process::Output::Output::Null),
		Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
		None,
	) {
		// Hard cap so a misbehaving rc-file (network call in `.zshrc`,
		// blocking `read`) doesn't stall boot. 800 ms from spawn keeps
		// the worst-case main-thread stall under one frame of perceived
		// launch delay; the merge must stay on the single-threaded boot
		// path because `set_var` is unsound once Tokio workers exist.
		Ok(Child) => {
			let Clock: std::sync::Arc<dyn Hosted::Time::Clock::Clock> =
				std::sync::Arc::new(Hosted::Time::System_Clock::System_Clock::New());

			let Deadline = Clock.Uptime() + Duration::from_millis(800);

			Some(Probe { Child, Clock, Deadline })
		},

		Err(_) => None,
	}
}

use std::time::Duration;

use Hosted::Time::Clock::Clock as _;

use super::{
	super::{
		Environment::IsTTY::Fn as IsTTY,
		State::Probe::StateProbe as Probe,
	},
	DefaultShell::Fn as DefaultShell,
};
