//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Environment::IsTTY: returns true when stdin is a terminal, meaning the parent shell already exported its environment

/// Returns true when stdin is a terminal, meaning the parent shell already
/// exported its environment.
pub(crate) fn Fn() -> bool {
	// `IsTerminal` (stable since Rust 1.70) wraps platform isatty
	// without pulling in libc. Stdin is the right fd to probe -
	// Mountain redirects stdout/stderr to its own logger, so those
	// always look "non-tty" even from a real terminal.
	use std::io::IsTerminal;

	std::io::stdin().is_terminal()
}

use std::time::Duration;
