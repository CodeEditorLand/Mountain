//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceReload: `extensionhostdebugservice:reload` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, RunTime, SessionID) -> Result<Value, String>`:
//!   resolves the target sidecar from the debug session registered under
//!   `SessionID` (`DebugSessionEntry.SideCarIdentifier`, default
//!   `cocoon-main`), emits `sky://exthost/debug-reload` with
//!   `{ phase: "Reloading", sessionId, sidecar }`, and notifies that sidecar
//!   with `extensionHost.reload` and payload `{ sessionId }` (omitted when the
//!   session id is empty).
//! - Refuses a missing/not-ready extension host with an explicit error
//!   (`extensionhostdebugservice:reload: extension host not ready: ...`) when
//!   no Cocoon process exists or the resolved sidecar is not connected
//!   (mechanism: `GetCocoonPID` / `Vine::Client::IsClientConnected`).
//! - Refuses a failed notification with the underlying Vine error; a
//!   `sky://exthost/debug-reload` event with `phase: "Failed"` is emitted
//!   before the error is returned.
//! - Reload reattaches through the existing health-monitor restart path:
//!   the vanilla ext host terminates (deactivate + storage flush) and exits
//!   the Cocoon process; `MonitorCocoonHealthTask` observes the exit and
//!   schedules `SpawnRestartHandler`'s respawn after its 1 s backoff. The
//!   handler calls `PrepareReloadRestart` before sending so a one-shot
//!   `ForceRestart` bypasses an exhausted crash-loop budget, and polls
//!   `PollCocoonExit` + `GetCocoonPID` for a different PID for up to 15 s
//!   (ext-host 5 s budget + Cocoon flush + 1 s backoff + spawn margin). On
//!   success it emits `sky://exthost/debug-reload` with
//!   `{ phase: "Reattached", sessionId, sidecar, pid }` and answers the discard
//!   ack.
//! - On a 15 s timeout, `MUST` call `HardKillCocoon` (hard-kill only on
//!   timeout), queue the respawn through `ScheduleReloadRestart` (the hard
//!   kill takes the child handle before the monitor can observe the exit), and
//!   wait up to 10 s more for the new PID; a still missing new PID emits
//!   `phase: "Failed"` and returns an explicit error.
//!
//! ## Limits
//!
//! - Does not call `InitializeCocoon` itself: that would race the health
//!   monitor's restart thread (a second Cocoon on the same gRPC port). If the
//!   monitor's single restart attempt fails, reload returns an explicit error
//!   and the caller must retry.
//! - The reload's `ForceRestart` grants one fresh restart budget; the normal
//!   crash-loop ceiling still applies to later failures. A failed notification
//!   calls `CancelReloadRestart` so the force flag is not left armed.
//! - Does not verify the reattached host's handshake or extension activation;
//!   it reports only that a new Cocoon PID appeared.
//! - A graceful exit whose health-monitor restart is already pending when the
//!   timeout hard-kill runs can lose its exit event; the recovery wait still
//!   covers a monitor that observes the forced kill.

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use Common::IPC::SkyEvent;

use crate::{
	ProcessManagement::CocoonManagement::{
		CancelReloadRestart,
		GetCocoonPID,
		HardKillCocoon,
		PollCocoonExit,
		PrepareReloadRestart,
		ScheduleReloadRestart,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Default sidecar identifier hosting the Cocoon extension host.
const DefaultSideCar:&str = "cocoon-main";

/// Budget for the graceful reload + health-monitor respawn to produce a new
/// Cocoon PID.
const ReattachBudgetMilliseconds:u64 = 15_000;

/// Budget after a timeout hard-kill for the health-monitor respawn.
const RecoveryBudgetMilliseconds:u64 = 10_000;

/// Poll interval for the new Cocoon PID.
const ReattachPollMilliseconds:u64 = 100;

/// Resolves the sidecar that hosts `SessionID`, falling back to `cocoon-main`.
fn SideCarOf(RunTime:&ApplicationRunTime, SessionID:&str) -> String {
	if SessionID.is_empty() {
		return DefaultSideCar.to_string();
	}

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)
		.map(|Session| Session.SideCarIdentifier)
		.filter(|SideCar| !SideCar.is_empty())
		.unwrap_or_else(|| DefaultSideCar.to_string())
}

/// Emits one `sky://exthost/debug-reload` lifecycle phase; emit failures are
/// logged only.
fn EmitReloadPhase<R:tauri::Runtime>(
	ApplicationHandle:&AppHandle<R>,
	Payload:Value,
) {
	match ApplicationHandle.emit(SkyEvent::Enum::ExtHostDebugReload.AsStr(), Payload) {
		Err(Error) => {
			dev_log!(
				"exthost",
				"warn: extensionhostdebugservice:reload emit failed: {}",
				Error
			);
		},

		Ok(_) => {},
	}
}

/// Waits for `GetCocoonPID` to report a PID different from `OldPID`.
async fn WaitForNewPID(OldPID:u32, BudgetMilliseconds:u64) -> Option<u32> {
	let Deadline = tokio::time::Instant::now()
		+ Duration::from_millis(BudgetMilliseconds);

	loop {
		let _ = PollCocoonExit().await;

		if let Some(PID) = GetCocoonPID() {
			if PID != OldPID {
				return Some(PID);
			}
		}

		if tokio::time::Instant::now() >= Deadline {
			return None;
		}

		tokio::time::sleep(Duration::from_millis(ReattachPollMilliseconds))
			.await;
	}
}

/// Emits the debug-reload event, tells Cocoon to reload, and waits for the
/// health-monitor respawn to reattach a fresh host.
///
/// # Errors
///
/// Returns an explicit error when the extension host is not ready, the
/// `extensionHost.reload` notification cannot be sent, or no new Cocoon PID
/// appears within the reattach/recovery budgets.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	SessionID:String,
) -> Result<Value, String> {
	let SessionLabel = if SessionID.is_empty() {
		"-"
	} else {
		SessionID.as_str()
	};

	dev_log!(
		"exthost",
		"extensionhostdebugservice:reload id={}",
		SessionLabel
	);

	let SideCar = SideCarOf(&RunTime, &SessionID);

	let OldPID = match GetCocoonPID() {
		Some(PID) => PID,

		None => {
			return Err(format!(
				"extensionhostdebugservice:reload: extension host not ready: \
				 no Cocoon process is running (session '{}', sidecar '{}')",
				SessionLabel, SideCar
			));
		},
	};

	if !crate::Vine::Client::IsClientConnected::Fn(&SideCar) {
		return Err(format!(
			"extensionhostdebugservice:reload: extension host not ready: \
			 sidecar '{}' is not connected (session '{}')",
			SideCar, SessionLabel
		));
	}

	EmitReloadPhase(
		&ApplicationHandle,
		json!({
			"phase": "Reloading",
			"sessionId": SessionID.as_str(),
			"sidecar": SideCar.as_str(),
		}),
	);

	// User-initiated reload: clear any shutdown suppression and arm the
	// one-shot budget-bypassing restart before the ext host is told to reload.
	PrepareReloadRestart().await;

	let Parameters = if SessionID.is_empty() {
		json!({})
	} else {
		json!({ "sessionId": SessionID.as_str() })
	};

	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		SideCar.clone(),
		"extensionHost.reload".to_string(),
		Parameters,
	)
	.await
	{
		CancelReloadRestart().await;

		dev_log!(
			"exthost",
			"warn: extensionhostdebugservice:reload notify failed: {}",
			Error
		);

		EmitReloadPhase(
			&ApplicationHandle,
			json!({
				"error": Error.to_string(),
				"phase": "Failed",
				"sessionId": SessionID.as_str(),
				"sidecar": SideCar.as_str(),
			}),
		);

		return Err(format!(
			"extensionhostdebugservice:reload: failed to notify sidecar '{}' \
			 (session '{}'): {}",
			SideCar, SessionLabel, Error
		));
	}

	let mut NewPID = WaitForNewPID(OldPID, ReattachBudgetMilliseconds).await;

	if NewPID.is_none() {
		dev_log!(
			"exthost",
			"warn: extensionhostdebugservice:reload: no reattached Cocoon \
			 within {} ms; hard-killing the old host (session '{}')",
			ReattachBudgetMilliseconds,
			SessionLabel
		);

		HardKillCocoon().await;

		// `HardKillCocoon` takes the child handle without recording an exit, so
		// the health monitor cannot schedule the respawn for this path. Queue
		// it directly on the restart worker.
		ScheduleReloadRestart().await;

		NewPID = WaitForNewPID(OldPID, RecoveryBudgetMilliseconds).await;
	}

	match NewPID {
		Some(PID) => {
			EmitReloadPhase(
				&ApplicationHandle,
				json!({
					"pid": PID,
					"phase": "Reattached",
					"sessionId": SessionID.as_str(),
					"sidecar": SideCar.as_str(),
				}),
			);

			dev_log!(
				"exthost",
				"extensionhostdebugservice:reload: reattached new Cocoon PID \
				 {} (session '{}')",
				PID,
				SessionLabel
			);

			Store::Discard::Ack(Store::Discard::Reason::New(
				"ExtensionHost:DebugServiceReload",
			))
		},

		None => {
			EmitReloadPhase(
				&ApplicationHandle,
				json!({
					"phase": "Failed",
					"sessionId": SessionID.as_str(),
					"sidecar": SideCar.as_str(),
				}),
			);

			Err(format!(
				"extensionhostdebugservice:reload: extension host did not \
				 reattach within {} ms + {} ms recovery (session '{}', \
				 sidecar '{}')",
				ReattachBudgetMilliseconds,
				RecoveryBudgetMilliseconds,
				SessionLabel,
				SideCar
			))
		},
	}
}
