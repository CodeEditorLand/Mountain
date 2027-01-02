//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::StopProcessSupervisor: stop the supervised Cocoon child
//!
//! ## Contract
//!
//! - `Fn()`: reads the
//!   `Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("
//!   cocoon")` and stops the active child through
//!   `Supervisor::Runtime::Control::Stop::Fn("cocoon")` plus a 2 s
//!   `Wait_Stopped` bound; an already settled child logs the historical
//!   "already exited" line, an idle/backing-off entry cancels a pending
//!   backoff, and the mirrored `CocoonPID` is cleared. An absent supervisor
//!   entry is a no-op.
//! - This is the single process-supervisor stop action for the reload/restart
//!   lifecycle (`RunTime::Lifecycle`) and the `HardKillCocoon` composite.
//!
//! ## Limits
//!
//! - Does not clear session-scope registries; `ReleaseSessionScope` owns that
//!   and the lifecycle orders it after this phase.
//! - Does not guarantee the OS has reaped the direct child if the 2 s wait
//!   expires; the supervisor actor still reaps it when the runner returns.

/// Stops the supervised `"cocoon"` child and clears the mirrored PID.
pub(crate) async fn Fn() {
	match Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
		"cocoon",
	) {
		Some(Snapshot) => {
			use Hosted::Platform::Process::Supervisor::Phase;

			match Snapshot.Phase {
				Phase::Starting | Phase::Ready | Phase::Stopping => {
					if Snapshot.Phase != Phase::Stopping {
						dev_log!(
							"cocoon",
							"[CocoonShutdown] Child PID {} still alive after \
							 $shutdown; sending SIGKILL.",
							Snapshot.PID.unwrap_or(0)
						);
					}

					let _ =
						Hosted::Platform::Process::Supervisor::Runtime::Control::Stop::Fn("cocoon");

					let _ = tokio::time::timeout(
						std::time::Duration::from_secs(2),

						Hosted::Platform::Process::Supervisor::Runtime::Control::Wait_Stopped::Fn(
							"cocoon",
						),
					)
					.await;
				},

				Phase::Stopped | Phase::Failed => {
					dev_log!(
						"cocoon",
						"[CocoonShutdown] Child PID {} already exited; \
						 clearing handle.",
						Snapshot
							.Last_Exit
							.as_ref()
							.map(|Facts| Facts.PID)
							.unwrap_or(0)
					);
				},

				Phase::Idle | Phase::Backing_Off => {
					// No live child: a pending backoff is cancelled by the
					// stop request and a fresh launch clears the rest.
					let _ =
						Hosted::Platform::Process::Supervisor::Runtime::Control::Stop::Fn("cocoon");
				},
			}
		},

		None => {},
	}

	super::super::super::State::CocoonPID::Const
		.store(0, std::sync::atomic::Ordering::Relaxed);
}

use crate::dev_log;
