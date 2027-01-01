//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Dispatch::Fn: extensionhostdebugservice reload handler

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

	let SessionLabel =
		if SessionID.is_empty() { "-" } else { SessionID.as_str() };

	dev_log!("exthost", "extensionhostdebugservice:reload id={}", SessionLabel);

	let SideCar = crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Shared::SideCarOf::Fn(&RunTime, &SessionID);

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

	if !Vine::Client::Connection::IsClientConnected::Fn(&SideCar) {
		return Err(format!(
			"extensionhostdebugservice:reload: extension host not ready: \
			 sidecar '{}' is not connected (session '{}')",
			SideCar, SessionLabel
		));
	}

	let mut Lifecycle = crate::RunTime::Lifecycle::Run::Begin(
		crate::RunTime::Lifecycle::Flow::Debug_Service_Reload,
	)
	.map_err(|Error| {
		format!(
			"extensionhostdebugservice:reload: lifecycle begin refused: {Error}"
		)
	})?;

	super::super::Lifecycle::EmitReloadPhase::Fn(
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

	Lifecycle.Complete(crate::RunTime::Lifecycle::Phase::Quiesce).map_err(
		|Error| {
			format!(
				"extensionhostdebugservice:reload: quiesce refused: {Error}"
			)
		},
	)?;

	crate::ApplicationState::Internal::Persistence::MementoStore::Flush_All();

	Lifecycle
		.Complete(crate::RunTime::Lifecycle::Phase::Save_Persistence)
		.map_err(|Error| {
			format!(
				"extensionhostdebugservice:reload: save-persistence refused: {Error}"
			)
		})?;

	let Parameters = if SessionID.is_empty() {
		json!({})
	} else {
		json!({ "sessionId": SessionID.as_str() })
	};

	if let Err(Error) = Vine::Client::Dispatch::SendNotification::Fn(
		SideCar.clone(),

		"extensionHost.reload".to_string(),

		Parameters,
	)
	.await
	{
		// swallow-policy: justified: Lifecycle.Fail refusal only means the
		// phase was not current; the error is reported by the caller
		let _ = Lifecycle.Fail(
			crate::RunTime::Lifecycle::Phase::Stop_Process_Supervisor,

			Error.to_string(),
		);

		CancelReloadRestart().await;

		dev_log!(
			"exthost",

			"warn: extensionhostdebugservice:reload notify failed: {}",

			Error
		);

		super::super::Lifecycle::EmitReloadPhase::Fn(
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

	Lifecycle
		.Complete(crate::RunTime::Lifecycle::Phase::Stop_Process_Supervisor)
		.map_err(|Error| {
			format!(
				"extensionhostdebugservice:reload: stop-process-supervisor refused: {Error}"
			)
		})?;

	let mut NewPID = super::super::Lifecycle::WaitForNewPID::Fn(
		OldPID,

		super::super::Contract::ReattachBudgetMilliseconds::Const,
	)
	.await;

	Lifecycle.Complete(crate::RunTime::Lifecycle::Phase::Start).map_err(
		|Error| {
			format!("extensionhostdebugservice:reload: start refused: {Error}")
		},
	)?;

	if NewPID.is_none() {
		dev_log!(
			"exthost",

			"warn: extensionhostdebugservice:reload: no reattached Cocoon \
			 within {} ms; hard-killing the old host (session '{}')",
			super::super::Contract::ReattachBudgetMilliseconds::Const,

			SessionLabel
		);

		HardKillCocoon().await;

		// `HardKillCocoon` takes the child handle without recording an exit, so
		// the health monitor cannot schedule the respawn for this path. Queue
		// it directly on the restart worker.
		ScheduleReloadRestart().await;

		NewPID = super::super::Lifecycle::WaitForNewPID::Fn(
			OldPID,

			super::super::Contract::RecoveryBudgetMilliseconds::Const,
		)
		.await;
	}

	match NewPID {
		Some(PID) => {
			Lifecycle
				.Complete(crate::RunTime::Lifecycle::Phase::Readiness)
				.map_err(|Error| {
					format!(
						"extensionhostdebugservice:reload: readiness refused: {Error}"
					)
				})?;

			super::super::Lifecycle::EmitReloadPhase::Fn(
				&ApplicationHandle,

				json!({
					"phase": "Reattached",
					"pid": PID,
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

			Lifecycle
				.Complete(crate::RunTime::Lifecycle::Phase::Restore)
				.map_err(|Error| {
					format!(
						"extensionhostdebugservice:reload: restore refused: {Error}"
					)
				})?;

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"ExtensionHost:DebugServiceReload",
				),
			)
		},

		None => {
			// swallow-policy: justified: Lifecycle.Fail refusal only means the
			// phase was not current; the error is reported by the caller
			let _ = Lifecycle.Fail(
				crate::RunTime::Lifecycle::Phase::Readiness,

				String::from(
					"no new Cocoon PID within reattach and recovery budgets",
				),
			);

			super::super::Lifecycle::EmitReloadPhase::Fn(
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
				super::super::Contract::ReattachBudgetMilliseconds::Const,

				super::super::Contract::RecoveryBudgetMilliseconds::Const,

				SessionLabel,

				SideCar
			))
		},
	}
}

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};

use tauri::AppHandle;

use crate::{
	ProcessManagement::CocoonManagement::{
		Lifecycle::{
			CancelReloadRestart::Fn as CancelReloadRestart,
			HardKillCocoon::Fn as HardKillCocoon,
			PollCocoonExit::Fn as PollCocoonExit,
			PrepareReloadRestart::Fn as PrepareReloadRestart,
			ScheduleReloadRestart::Fn as ScheduleReloadRestart,
		},
		State::GetCocoonPID::Fn as GetCocoonPID,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
