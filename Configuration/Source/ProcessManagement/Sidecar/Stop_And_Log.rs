//! # LibraryMountain::ProcessManagement::Sidecar::Stop_And_Log: shared supervisor stop with historical logs
//!
//! ## Contract
//!
//! - `Fn(Kind)` reads the supervisor snapshot for `Kind::Name`; for `Starting`/`Ready`/`Stopping`
//!   it logs the historical `<Shutdown> Child PID ... still alive ...` line unless already
//!   `Stopping`, calls `Control::Stop`, and waits up to 2 s for `Wait_Stopped`.
//! - `Stopped`/`Failed` logs the historical already-exited line using `Snapshot.Last_Exit.PID`;
//!   `Idle`/`Backing_Off` sends Stop to cancel a pending backoff; an absent entry is a no-op.
//!
//! ## Limits
//!
//! - Does not clear session-scope registries; `Release_Session_Scope` owns that.

/// Stops the supervised child for `Kind` and logs the historical shutdown lines.
pub(crate) async fn Fn(Kind: crate::ProcessManagement::Sidecar::Kind::Kind) {
	match Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
		Kind.Name(),
	) {
		Some(Snapshot) => {
			use Hosted::Platform::Process::Supervisor::Supervisor_State::Phase;

			match Snapshot.Phase {
				Phase::Starting | Phase::Ready | Phase::Stopping => {
					if Snapshot.Phase != Phase::Stopping {
						crate::dev_log!(
							Kind.Tag(),
							"[{}Shutdown] Child PID {} still alive after $shutdown; sending SIGKILL.",
							Kind.Label(),
							Snapshot.PID.unwrap_or(0)
						);
					}

					let _ = Hosted::Platform::Process::Supervisor::Runtime::Control::Stop::Fn(
						Kind.Name(),
					);

					let _ = tokio::time::timeout(
						std::time::Duration::from_secs(2),

						Hosted::Platform::Process::Supervisor::Runtime::Control::Wait_Stopped::Fn(
							Kind.Name(),
						),
					)
					.await;
				},

				Phase::Stopped | Phase::Failed => {
					crate::dev_log!(
						Kind.Tag(),
						"[{}Shutdown] Child PID {} already exited; clearing handle.",
						Kind.Label(),
						Snapshot
							.Last_Exit
							.as_ref()
							.map(|Facts| Facts.PID)
							.unwrap_or(0)
					);
				},

				Phase::Idle | Phase::Backing_Off => {
					let _ = Hosted::Platform::Process::Supervisor::Runtime::Control::Stop::Fn(
						Kind.Name(),
					);
				},
			}
		},

		None => {},
	}
}
