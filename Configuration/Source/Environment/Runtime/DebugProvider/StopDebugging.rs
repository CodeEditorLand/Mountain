//! # LibraryMountain::Environment::Runtime::DebugProvider::StopDebugging: session stop
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <SessionID>) -> Result<(), Error_Common::Enum>`: sends
//!   a graceful DAP `disconnect` frame when the session has a live stdin
//!   sender, stops any ext-host inline adapter through
//!   `ExtHostDebugService.$stopDASession(handle)`, unregisters the session
//!   (closing its stdin pipe), notifies Cocoon
//!   `ExtHostDebugService.$acceptDebugSessionTerminated(sessionDTO)` on the
//!   owning sidecar (default `cocoon-main`) and emits `sky://debug/sessionEnd`.
//! - `MUST` tolerate unknown sessions and serialize/send/notify failures and
//!   always return `Ok(())`.
//!
//! ## Limits
//!
//! - Always returns `Ok(())`: failures are logged, not reported to the caller.
//! - The termination DTO carries only `{ id, type }` because `DebugState` does
//!   not retain the resolved configuration; the ext host reuses its cached
//!   session for a known id.

/// Stops a debug session and emits termination notifications.
///
/// Always returns `Ok(())`; failures are logged and tolerated.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	SessionID:String,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"exthost",

		"[DebugProvider] StopDebugging request for session '{}'",

		SessionID
	);

	// Try a graceful DAP `disconnect` first so the adapter can flush
	// pending state and let the debuggee detach cleanly. Failures
	// are logged-and-tolerated; the unregister below force-closes
	// the stdin pipe regardless.
	let SessionEntry =
		Environment.ApplicationState.Feature.Debug.GetDebugSession(&SessionID);

	match SessionEntry.as_ref() {
		Some(Entry) => {
			match Entry.Body.StdinSender.Sender() {
				Some(Sender) => {
					let DisconnectRequest = json!({
						"arguments": { "restart": false, "terminateDebuggee": true },
						"command": "disconnect",
						"seq": 0,
						"type": "request",
					});

					match serde_json::to_vec(&DisconnectRequest) {
						Ok(Body) => {
							let Header = format!(
								"Content-Length: {}\r\n\r\n",

								Body.len()
							);

							let mut Frame =
								Vec::with_capacity(Header.len() + Body.len());

							Frame.extend_from_slice(Header.as_bytes());

							Frame.extend_from_slice(&Body);

							let _ = Sender.send(Frame);
						},

						Err(_) => {},
					}
				},

				None => {},
			}
		},

		None => {},
	}

	// Drop the entry. The drained `Sender` clone in the in-flight
	// stdin writer task will see the channel close on its next `recv`
	// and shut the adapter's stdin, which most adapters interpret
	// as a graceful disconnect.
	if let Some(AdapterHandle) = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugAdapterHandle(&SessionID)

	{
		let TargetSidecar = SessionEntry
			.as_ref()
			.map(|Entry| Entry.Body.SideCarIdentifier.clone())
			.unwrap_or_else(|| "cocoon-main".to_string());

		let StopMethod = format!(
			"{}$stopDASession",

			Target::Enum::ExtHostDebugService.GetTargetPrefix()
		);

		match crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
			&{
				let Eliminated:Arc<dyn IPC::Provider::IPCProviderTrait> =
					Environment.Require();

				Eliminated
			},

			&TargetSidecar,

			&StopMethod,

			json!([AdapterHandle]),

			5000,
		)
		.await
		{
			Ok(_) => {},

			Err(Error) => {
				dev_log!(
					"exthost",

					"warn: [DebugProvider] $stopDASession failed for session \
					 '{}': {:?}",
					SessionID,

					Error
				);
			},
		}

		#[cfg(not(feature = "ReactorDebug"))]
		let _ = Environment
			.ApplicationState
			.Feature
			.Debug
			.UnregisterDebugAdapterHandle(&SessionID);

		#[cfg(feature = "ReactorDebug")]
		let _ = Environment
			.ApplicationState
			.Feature
			.Debug
			.UnregisterDebugAdapterHandle(&SessionID)
			.await;
	}

	#[cfg(not(feature = "ReactorDebug"))]
	let _ = Environment
		.ApplicationState
		.Feature
		.Debug
		.UnregisterDebugSession(&SessionID);

	#[cfg(feature = "ReactorDebug")]
	let _ = Environment
		.ApplicationState
		.Feature
		.Debug
		.UnregisterDebugSession(&SessionID)
		.await;

	let TerminationSidecar = SessionEntry
		.as_ref()
		.map(|Entry| Entry.Body.SideCarIdentifier.clone())
		.unwrap_or_else(|| "cocoon-main".to_string());

	let TerminationDTO = match SessionEntry.as_ref() {
		Some(Entry) => {
			json!({
				"id": SessionID.clone(),
				"type": Entry.Body.DebugType.clone(),
			})
		},

		None => json!({ "id": SessionID.clone() }),
	};

	match {
		let Eliminated:Arc<dyn IPC::Provider::IPCProviderTrait> = Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		TerminationSidecar,

		format!(
			"{}$acceptDebugSessionTerminated",

			Target::Enum::ExtHostDebugService.GetTargetPrefix()
		),

		json!([TerminationDTO]),
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"exthost",

				"warn: [DebugProvider] StopDebugging notification failed for \
				 '{}': {:?}",
				SessionID,

				error
			);
		},

		Ok(_) => {},
	}

	// Sky renderer event (not a Cocoon protocol wire): stays on the direct
	// `emit` path and a failed emit is logged rather than silently discarded.
	if let Err(Error) = Environment.ApplicationHandle.emit(
		"sky://debug/sessionEnd",

		json!({ "sessionId": SessionID.clone() }),
	) {
		dev_log!(
			"exthost",

			"warn: [DebugProvider] sky://debug/sessionEnd emit failed for \
			 '{}': {}",
			SessionID,

			Error
		);
	}

	Ok(())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};

use serde_json::json;

use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
