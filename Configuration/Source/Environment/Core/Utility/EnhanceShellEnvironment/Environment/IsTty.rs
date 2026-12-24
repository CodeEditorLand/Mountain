//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Environment::IsTty: leaf

use std::time::Duration;

use super::super::Launch::Fn::Fn as Fn;
/// Returns true when stdin is a terminal, meaning the parent shell already
/// exported its environment.
pub(in crate::Environment::Core::Utility::EnhanceShellEnvironment) fn Fn() -> bool {
	// `IsTerminal` (stable since Rust 1.70) wraps platform isatty
	// without pulling in libc. Stdin is the right fd to probe -
	// Mountain redirects stdout/stderr to its own logger, so those
	// always look "non-tty" even from a real terminal.
	use std::io::IsTerminal;

	std::io::stdin().is_terminal()
}
