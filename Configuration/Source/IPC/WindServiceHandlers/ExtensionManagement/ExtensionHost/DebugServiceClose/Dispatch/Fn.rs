//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceClose::Dispatch::Fn: extensionhostdebugservice close handler

/// Emits the debug-close event and tells Cocoon to close its extension host.
///
/// # Errors
///
/// Returns an explicit error when the extension host is not ready or the
/// `extensionHost.close` notification cannot be sent.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	SessionID: String,
) -> Result<Value, String> {
	let SessionLabel =
		if SessionID.is_empty() { "-" } else { SessionID.as_str() };

	dev_log!("exthost", "extensionhostdebugservice:close id={}", SessionLabel);

	let SideCar = crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::Shared::SideCarOf::Fn(&RunTime, &SessionID);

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

	if !Vine::Client::Connection::IsClientConnected::Fn(&SideCar) {
		return Err(format!(
			"extensionhostdebugservice:close: extension host not ready: \
			 sidecar '{}' is not connected (session '{}')",
			SideCar, SessionLabel
		));
	}

	// A close is deliberate: suppress the health monitor's automatic respawn
	// before the ext host is asked to terminate.
	SuppressRestart().await;

	super::super::Contract::EmitClosePhase::Fn(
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

	if let Err(Error) = Vine::Client::Dispatch::SendNotification::Fn(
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

		super::super::Contract::EmitClosePhase::Fn(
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

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock.Uptime().saturating_add(Duration::from_millis(
		super::super::Contract::ExitBudgetMilliseconds::Const,
	));

	let mut ExitObserved = false;

	while Clock.Uptime() < Deadline {
		// swallow-policy: justified: PollCocoonExit updates the exit state; the
		// PID/exit probes below are authoritative
		let _ = PollCocoonExit().await;

		if GetCocoonPID() != Some(InitialPID) || Last_Exit() != InitialExit {
			ExitObserved = true;

			break;
		}

		tokio::time::sleep(Duration::from_millis(
			super::super::Contract::ExitPollMilliseconds::Const,
		))
		.await;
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
			super::super::Contract::ExitBudgetMilliseconds::Const,
			SessionLabel
		);

		HardKillCocoon().await;
	}

	super::super::Contract::EmitClosePhase::Fn(
		&ApplicationHandle,
		json!({
			"forced": !ExitObserved,
			"phase": "Exited",
			"sessionId": SessionID.as_str(),
			"sidecar": SideCar.as_str(),
		}),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"ExtensionHost:DebugServiceClose",
		),
	)
}

use std::{sync::Arc, time::Duration};

use serde_json::{Value, json};
use tauri::AppHandle;

use crate::{
	ProcessManagement::CocoonManagement::{
		Lifecycle::{
			AllowRestart::Fn as AllowRestart,
			HardKillCocoon::Fn as HardKillCocoon,
			PollCocoonExit::Fn as PollCocoonExit,
			SuppressRestart::Fn as SuppressRestart,
		},
		State::{GetCocoonPID::Fn as GetCocoonPID, Last_Exit::Fn as Last_Exit},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
