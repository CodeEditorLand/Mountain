//! # LibraryMountain::ProcessManagement::CocoonManagement::Health::MonitorCocoonHealthTask::Fn: health monitor loop
//!
//! ## Contract
//!
//! - `Fn()`: loops every `Contract::HealthCheckIntervalSeconds::Const`, reads
//!   `Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("
//!   cocoon")` and logs the healthy PID while the phase is `Ready`; exits when
//!   the child is gone (`Stopped`, `Failed`, `Idle` or `Backing_Off`) because a
//!   respawn starts a fresh monitor.
//!
//! ## Limits
//!
//! - Does not restart the process itself and does not detect exits: the
//!   supervisor actor observes the exit and its event sink records it.

/// Monitors the Cocoon child until it exits or the handle is absent, logging
/// healthy ticks while it is ready.
pub(crate) async fn Fn() {
	loop {
		tokio::time::sleep(Duration::from_secs(
			HealthCheckIntervalSeconds::Const,
		))
		.await;

		let Some(Snapshot) =
			Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
				"cocoon",
			)
		else {
			return;
		};

		match Snapshot.Phase {
			Hosted::Platform::Process::Supervisor::Phase::Ready => {
				dev_log!(
					"cocoon",
					"[CocoonHealth] Cocoon process is healthy [PID: {}]",
					Snapshot.PID.unwrap_or(0)
				);
			},

			Hosted::Platform::Process::Supervisor::Phase::Starting => {},

			_ => return,
		}
	}
}

use std::time::Duration;

use crate::{
	ProcessManagement::CocoonManagement::Contract::HealthCheckIntervalSeconds,
	dev_log,
};
