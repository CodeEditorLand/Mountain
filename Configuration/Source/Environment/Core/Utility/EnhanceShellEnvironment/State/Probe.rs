//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::State::Probe: leaf

/// In-flight `$SHELL -ilc env` capture started by [`Begin`]. The shell
/// runs concurrently with the rest of the pre-runtime boot work (log-sink
/// open, `.env.Land` probing); [`Probe::Finish`] joins it with a bounded
/// deadline and merges the result into `std::env`. The child is an owned
/// `Hosted::Process::Child`; dropping an unsettled probe terminates its tree.
pub struct Struct {
	/// Spawned interactive shell process.
	pub(crate) Child:Hosted::Process::Child,

	/// Instant after which the probe stops waiting for the shell.
	pub(crate) Deadline:std::time::Instant,
}

pub mod Finish;

use std::time::Duration;
