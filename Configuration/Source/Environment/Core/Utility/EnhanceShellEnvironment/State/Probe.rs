//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::State::Probe: in-flight `$SHELL -ilc env` capture started by [`Begin`]

/// In-flight `$SHELL -ilc env` capture started by [`Begin`]. The shell
/// runs concurrently with the rest of the pre-runtime boot work (log-sink
/// open, `.env.Land` probing); [`Probe::Finish`] joins it with a bounded
/// deadline and merges the result into `std::env`. The child is an owned
/// `Hosted::Process::Child::Child`; dropping an unsettled probe terminates its tree.
pub struct StateProbe {
	/// Spawned interactive shell process.
	pub(crate) Child: Hosted::Process::Child::Child,

	/// Monotonic uptime after which the probe stops waiting for the shell.
	pub(crate) Deadline: Duration,

	/// Injected monotonic clock for the probe deadline.
	pub(crate) Clock: std::sync::Arc<dyn Hosted::Time::Clock::Clock>,
}

pub mod Finish;

use std::time::Duration;
