//! # LibraryMountain::RunTime::Lifecycle::Extension_Host_Restart: restart Cocoon through the ordered lifecycle
//!
//! ## Contract
//!
//! - `ApplicationRunTime::Restart_Extension_Host(&ApplicationHandle)`: runs
//!   `Flow::Extension_Host_Restart` through `Run`/`Machine` in the canonical
//!   order: `Quiesce` (suppress automatic respawn while the hard stop runs),
//!   `Save_Persistence` (flush every queued `Hosted::Persistence` store through
//!   `MementoStore::Flush_All`), `Stop_Process_Supervisor`
//!   (`StopProcessSupervisor::Fn`, the shared
//!   `Hosted::Platform::Process::Supervisor` stop), `Release_Session_Scope`
//!   (`ReleaseSessionScope::Fn`, the shared `Hosted::SessionScope::SessionScope` owners),
//!   `Start` (`InitializeCocoon::Fn`, which re-enables restarts and spawns
//!   through the supervisor), `Readiness`
//!   (`Hosted::Platform::Process::Supervisor::Runtime::Query::Handle::Fn` for
//!   `"cocoon"` and `Runtime::Handle::Wait_Ready` when the child is
//!   `Starting`), and `Restore`.
//! - A start failure fails the `Start` phase and returns the underlying
//!   `InitializeCocoon` error; a readiness failure fails the `Readiness` phase
//!   and returns `Error_Common::Enum::Unknown` with the supervisor's last probe
//!   error. A refused transition returns `Error_Common::Enum::Unknown` naming
//!   the refusal and stops the flow.
//! - `Readiness` treats a missing/stopped supervisor entry as satisfied: the
//!   `Spawn=false` profile and a feature-gated build do not spawn a child, so
//!   there is nothing to await.
//!
//! ## Limits
//!
//! - `Restore` is a typed barrier for the existing launch owner: init data,
//!   language ids, terminal profiles and status-bar replay are already driven
//!   by `LaunchAndManageCocoonSideCar`; this flow does not duplicate them.
//! - Does not await the gRPC `cocoon-main` handshake; the launch owner's
//!   detached connect task owns that retry loop.

impl ApplicationRunTime {
	/// Restarts the supervised Cocoon extension host in canonical phase order.
	///
	/// # Errors
	///
	/// Returns the `InitializeCocoon` launch error, a readiness failure, or a
	/// lifecycle refusal wrapped as `Error_Common::Enum::Unknown`.
	pub async fn Restart_Extension_Host(
		&self,

		ApplicationHandle: &AppHandle,
	) -> Result<(), Error_Common::ErrorCommon> {
		let mut Lifecycle =
			Run::Begin(Flow::Extension_Host_Restart).map_err(To_Error)?;

		dev_log!(
			"lifecycle",
			"[Lifecycle] flow=extension-host-restart phase=quiesce"
		);

		// Quiesce: mark the upcoming exit deliberate so a racing health-monitor
		// tick cannot schedule a second Cocoon while the hard stop runs. The
		// Start phase's `InitializeCocoon` re-enables restarts before spawn.
		SuppressRestart::Fn().await;

		Lifecycle.Complete(Phase::Quiesce).map_err(To_Error)?;

		MementoStore::Flush_All();

		Lifecycle.Complete(Phase::Save_Persistence).map_err(To_Error)?;

		StopProcessSupervisor::Fn().await;

		Lifecycle.Complete(Phase::Stop_Process_Supervisor).map_err(To_Error)?;

		ReleaseSessionScope::Fn();

		Lifecycle.Complete(Phase::Release_Session_Scope).map_err(To_Error)?;

		if let Err(Error) =
			InitializeCocoon::Fn(ApplicationHandle, &self.Environment).await
		{
			// swallow-policy: justified: Lifecycle.Fail refusal only means the
			// phase was not current; the original error is returned
			let _ = Lifecycle.Fail(Phase::Start, format!("{Error}"));

			return Err(Error);
		}

		Lifecycle.Complete(Phase::Start).map_err(To_Error)?;

		if let Err(Reason) = Wait_Ready().await {
			// swallow-policy: justified: Lifecycle.Fail refusal only means the
			// phase was not current; the original error is returned
			let _ = Lifecycle.Fail(Phase::Readiness, Reason.clone());

			return Err(Error_Common::ErrorCommon::Unknown {
				Description: format!("Cocoon readiness failed: {Reason}"),
			});
		}

		Lifecycle.Complete(Phase::Readiness).map_err(To_Error)?;

		Lifecycle.Complete(Phase::Restore).map_err(To_Error)?;

		Ok(())
	}
}

/// Waits for the started Cocoon generation to satisfy supervisor readiness.
async fn Wait_Ready() -> Result<(), String> {
	match Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(
		"cocoon",
	) {
		Some(Snapshot) => {
			match Snapshot.Phase {
				Hosted::Platform::Process::Supervisor::Supervisor_State::Phase::Ready => Ok(()),

				Hosted::Platform::Process::Supervisor::Supervisor_State::Phase::Starting => {
					match Hosted::Platform::Process::Supervisor::Runtime::Query::Handle::Fn(
						"cocoon",
					) {
						Some(Handle) => {
							Handle.Wait_Ready().await.map_err(|Failure| {
								format!(
									"readiness timeout {:?}: {}",

									Failure.Timeout, Failure.Last_Error
								)
							})
						},

						None => {
							Err(String::from(
								"supervisor handle unavailable while starting",
							))
						},
					}
				},

				// Spawn=false / feature-gated / stopped: nothing to await.
				_ => Ok(()),
			}
		},

		None => Ok(()),
	}
}

fn To_Error(Error: Refusal) -> Error_Common::ErrorCommon {
	Error_Common::ErrorCommon::Unknown {
		Description: format!("reload lifecycle refused: {Error}"),
	}
}

use tauri::AppHandle;
use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::Internal::Persistence::MementoStore,
	ProcessManagement::CocoonManagement::Lifecycle::{
		InitializeCocoon,
		ReleaseSessionScope,
		StopProcessSupervisor,
		SuppressRestart,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::{Flow, Phase, Refusal, Run};
