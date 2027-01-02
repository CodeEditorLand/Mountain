//! # LibraryMountain::ProcessManagement::Sidecar::Health_Tick: shared sidecar health monitor loop
//!
//! ## Contract
//!
//! - `Fn(Kind)` loops every `Kind::Health_Interval_Seconds`, reads the supervisor snapshot
//!   for `Kind::Name`, logs the historical `[<Label>Health] <Label> process is healthy [PID: N]` line
//!   while `Ready`, and returns once the child leaves `Ready`/`Starting`.
//!
//! ## Limits
//!
//! - Does not restart or probe beyond supervisor phase readiness.

/// Monitors one sidecar child until it exits or the handle is absent.
pub(crate) async fn Fn(Kind: crate::ProcessManagement::Sidecar::Kind::Kind) {
	loop {
		tokio::time::sleep(std::time::Duration::from_secs(
			Kind.Health_Interval_Seconds(),
		))
		.await;

		let Some(Snapshot) =
			Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
				Kind.Name(),
			)
		else {
			return;
		};

		match Snapshot.Phase {
			Hosted::Platform::Process::Supervisor::Supervisor_State::Phase::Ready => {
				crate::dev_log!(
					Kind.Tag(),
					"[{}Health] {} process is healthy [PID: {}]",
					Kind.Label(),
					Kind.Label(),
					Snapshot.PID.unwrap_or(0)
				);
			},

			Hosted::Platform::Process::Supervisor::Supervisor_State::Phase::Starting => {},

			_ => return,
		}
	}
}
