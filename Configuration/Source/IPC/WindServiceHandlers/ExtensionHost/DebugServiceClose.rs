//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceClose: `extensionhostdebugservice:close` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, RunTime, SessionID) -> Result<Value, String>`:
//!   resolves the target sidecar from the debug session registered under
//!   `SessionID` (`DebugSessionEntry.SideCarIdentifier`, default
//!   `cocoon-main`), emits `sky://exthost/debug-close` with
//!   `{ phase: "ShutdownRequested", sessionId, sidecar }`, and notifies that
//!   sidecar with `extensionHost.close` and payload `{ sessionId }` (omitted
//!   when the session id is empty).
//! - Refuses a missing/not-ready extension host with an explicit error
//!   (`extensionhostdebugservice:close: extension host not ready: ...`) when
//!   no Cocoon process exists or the resolved sidecar is not connected
//!   (mechanism: `GetCocoonPID` / `Vine::Client::IsClientConnected`).
//! - Refuses a failed notification with the underlying Vine error; a
//!   `sky://exthost/debug-close` event with `phase: "Failed"` is emitted
//!   before the error is returned.
//! - After a delivered notification, waits up to 8 s for the Cocoon exit to be
//!   observed (`PollCocoonExit` / `GetCocoonPID` changed or a new `Last_Exit`
//!   record) — the ext-host deactivation budget (5 s) and Cocoon's
//!   storage-flush gate (1.5 s). `SuppressRestart` is called before the send so
//!   the health monitor records the exit without respawning Cocoon.
//!   `HardKillCocoon` is called only when the
//!   budget expires without an observed exit; the handler emits
//!   `sky://exthost/debug-close` with `phase: "Exited"` (and
//!   `forced: !ExitObserved`) and answers the discard ack afterwards.
//!
//! ## Limits
//!
//! - Does not await the ext host's exit directly (the child handle is private
//!   to `CocoonManagement`); `PollCocoonExit` checks it on each 100 ms poll,
//!   so detection no longer depends on the health monitor's 5 s tick.
//! - A restart already queued before `SuppressRestart` is dropped by
//!   `SpawnRestartHandler`'s suppression re-check; a launch already in progress
//!   can still complete and respawn Cocoon after a close.
//! - A graceful exit that the health monitor has not observed by the 8 s
//!   budget is reported only as a forced cleanup (the handler cannot tell an
//!   already-exited child from a stuck one without the private handle).

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use Common::IPC::SkyEvent;

use crate::{
	ProcessManagement::CocoonManagement::{
		AllowRestart,
		GetCocoonPID,
		HardKillCocoon,
		Last_Exit,
		PollCocoonExit,
		SuppressRestart,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Default sidecar identifier hosting the Cocoon extension host.
const DefaultSideCar:&str = "cocoon-main";

/// Ext-host deactivation budget (5 s) plus the Cocoon flush gate and margin.
const ExitBudgetMilliseconds:u64 = 8_000;

/// Poll interval for exit observation.
const ExitPollMilliseconds:u64 = 100;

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

/// Emits one `sky://exthost/debug-close` lifecycle phase; emit failures are
/// logged only.
fn EmitClosePhase<R:tauri::Runtime>(
	ApplicationHandle:&AppHandle<R>,
	Payload:Value,
) {
	match ApplicationHandle.emit(SkyEvent::Enum::ExtHostDebugClose.AsStr(), Payload) {
		Err(Error) => {
			dev_log!(
				"exthost",
				"warn: extensionhostdebugservice:close emit failed: {}",
				Error
			);
		},

		Ok(_) => {},
	}
}

/// Emits the debug-close event and tells Cocoon to close its extension host.
///
/// # Errors
///
/// Returns an explicit error when the extension host is not ready or the
/// `extensionHost.close` notification cannot be sent.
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
		"extensionhostdebugservice:close id={}",
		SessionLabel
	);

	let SideCar = SideCarOf(&RunTime, &SessionID);

	let InitialPID = match GetCocoonPID() {
		Some(PID) => PID,

		None => {
			return Err(format!(
				"extensionhostdebugservice:close: extension host not ready: \
				 no Cocoon process is running (session '{}', sidecar '{}')",
				SessionLabel, SideCar
			));
		},
	};

	if !crate::Vine::Client::IsClientConnected::Fn(&SideCar) {
		return Err(format!(
			"extensionhostdebugservice:close: extension host not ready: \
			 sidecar '{}' is not connected (session '{}')",
			SideCar, SessionLabel
		));
	}

	// A close is deliberate: suppress the health monitor's automatic respawn
	// before the ext host is asked to terminate.
	SuppressRestart().await;

	EmitClosePhase(
		&ApplicationHandle,
		json!({
			"phase": "ShutdownRequested",
			"sessionId": SessionID.as_str(),
			"sidecar": SideCar.as_str(),
		}),
	);

	let Parameters = if SessionID.is_empty() {
		json!({})
	} else {
		json!({ "sessionId": SessionID.as_str() })
	};

	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		SideCar.clone(),
		"extensionHost.close".to_string(),
		Parameters,
	)
	.await
	{
		// The close never reached the host: restore automatic restarts so a
		// later crash is not left without a health-monitor respawn.
		AllowRestart().await;

		dev_log!(
			"exthost",
			"warn: extensionhostdebugservice:close notify failed: {}",
			Error
		);

		EmitClosePhase(
			&ApplicationHandle,
			json!({
				"error": Error.to_string(),
				"phase": "Failed",
				"sessionId": SessionID.as_str(),
				"sidecar": SideCar.as_str(),
			}),
		);

		return Err(format!(
			"extensionhostdebugservice:close: failed to notify sidecar '{}' \
			 (session '{}'): {}",
			SideCar, SessionLabel, Error
		));
	}

	let InitialExit = Last_Exit();

	let Deadline = tokio::time::Instant::now()
		+ Duration::from_millis(ExitBudgetMilliseconds);

	let mut ExitObserved = false;

	while tokio::time::Instant::now() < Deadline {
		let _ = PollCocoonExit().await;

		if GetCocoonPID() != Some(InitialPID) || Last_Exit() != InitialExit {
			ExitObserved = true;

			break;
		}

		tokio::time::sleep(Duration::from_millis(ExitPollMilliseconds)).await;
	}

	if ExitObserved {
		dev_log!(
			"exthost",
			"extensionhostdebugservice:close: Cocoon exit observed (session \
			 '{}')",
			SessionLabel
		);
	} else {
		dev_log!(
			"exthost",
			"warn: extensionhostdebugservice:close: Cocoon did not exit \
			 within {} ms; hard-killing (session '{}')",
			ExitBudgetMilliseconds,
			SessionLabel
		);

		HardKillCocoon().await;
	}

	EmitClosePhase(
		&ApplicationHandle,
		json!({
			"forced": !ExitObserved,
			"phase": "Exited",
			"sessionId": SessionID.as_str(),
			"sidecar": SideCar.as_str(),
		}),
	);

	Store::Discard::Ack(Store::Discard::Reason::New(
		"ExtensionHost:DebugServiceClose",
	))
}
