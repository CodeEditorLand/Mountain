//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Launch::Fn: run `$SHELL -ilc env` and merge novel keys into `std::env`

/// Run `$SHELL -ilc env` and merge novel keys into `std::env`. `PATH` is
/// always replaced; every other existing variable is preserved. Caller is
/// expected to invoke this exactly once during boot, before any child process
/// is spawned.
pub fn Fn() {
	match Begin() {
		Some(Pending) => {
			Pending.Finish();
		},

		None => {},
	}
}

use std::time::Duration;

use super::Begin::Fn as Begin;
