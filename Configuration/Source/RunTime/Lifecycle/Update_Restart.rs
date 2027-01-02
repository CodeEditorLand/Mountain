//! # LibraryMountain::RunTime::Lifecycle::Update_Restart: restart the application after an update through the ordered lifecycle
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<Value, String>`: runs
//!   `Flow::Update_Restart` through `Run`/`Machine`: `Quiesce` (suppress the
//!   Cocoon respawn while every supervisor stops), `Save_Persistence` (flush
//!   every queued `Hosted::Persistence` store), `Stop_Process_Supervisor`
//!   (`StopProcessSupervisor` for `"cocoon"` and
//!   `Hosted::Platform::Process::Supervisor::Runtime::Control::Stop_All::Fn`
//!   for every other named child), `Release_Session_Scope`
//!   (`ReleaseSessionScope`), then `Start`, which calls `AppHandle::restart()`
//!   and exits the process.
//! - `Readiness` and `Restore` belong to the next boot and are not part of this
//!   flow's plan.
//! - A lifecycle refusal returns an explicit error string and does not restart
//!   the process; `AppHandle::restart()` never returns.
//!
//! ## Limits
//!
//! - Does not persist a final memento snapshot beyond flushing queued stores;
//!   the update path's caller already wrote the state it needs.
//! - Does not wait for the restarted process; Tauri replaces the current
//!   process image.

/// Runs the update-restart flow and restarts the process.
pub async fn Fn(ApplicationHandle: AppHandle) -> Result<Value, String> {
	let mut Lifecycle = Run::Begin(Flow::Update_Restart).map_err(To_Error)?;

	dev_log!("lifecycle", "[Lifecycle] flow=update-restart phase=quiesce");

	// Quiesce: mark the Cocoon exit deliberate while the supervisors stop.
	SuppressRestart::Fn().await;

	Lifecycle.Complete(Phase::Quiesce).map_err(To_Error)?;

	MementoStore::Flush_All();

	Lifecycle.Complete(Phase::Save_Persistence).map_err(To_Error)?;

	StopProcessSupervisor::Fn().await;

	let _ =
		Hosted::Platform::Process::Supervisor::Runtime::Control::Stop_All::Fn()
			.await;

	Lifecycle.Complete(Phase::Stop_Process_Supervisor).map_err(To_Error)?;

	ReleaseSessionScope::Fn();

	Lifecycle.Complete(Phase::Release_Session_Scope).map_err(To_Error)?;

	Lifecycle.Complete(Phase::Start).map_err(To_Error)?;

	// `restart()` calls std::process::exit internally - the `!` type coerces to
	// the handler's `Result<Value, String>` return type.
	ApplicationHandle.restart()
}

fn To_Error(Error: Refusal) -> String {
	format!("update restart lifecycle refused: {Error}")
}

use serde_json::Value;
use tauri::AppHandle;

use crate::{
	ApplicationState::Internal::Persistence::MementoStore,
	ProcessManagement::CocoonManagement::Lifecycle::{
		ReleaseSessionScope,
		StopProcessSupervisor,
		SuppressRestart,
	},
	dev_log,
};
use super::{Flow, Phase, Refusal, Run};
