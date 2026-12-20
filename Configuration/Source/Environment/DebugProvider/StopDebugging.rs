//! # Mountain::Environment::DebugProvider::StopDebugging: session stop
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <SessionID>) -> Result<(), Error_Common::Enum>`: sends
//!   a graceful DAP `disconnect` frame when the session has a live stdin
//!   sender, unregisters the session (closing its stdin pipe), notifies Cocoon
//!   `$onDidTerminateDebugSession` and emits `sky://debug/sessionEnd`.
//! - `MUST` tolerate unknown sessions and serialize/send/notify failures and
//!   always return `Ok(())`.
//!
//! ## Limits
//!
//! - Always returns `Ok(())`: failures are logged, not reported to the caller.
//! - Notifies `cocoon-main` directly rather than the session's owning sidecar.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::json;
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Stops a debug session and emits termination notifications.
///
/// Always returns `Ok(())`; failures are logged and tolerated.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	SessionID:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"exthost",
		"[DebugProvider] StopDebugging request for session '{}'",
		SessionID
	);

	// Try a graceful DAP `disconnect` first so the adapter can flush
	// pending state and let the debuggee detach cleanly. Failures
	// are logged-and-tolerated; the unregister below force-closes
	// the stdin pipe regardless.
	match Environment.ApplicationState.Feature.Debug.GetDebugSession(&SessionID)
	{
		Some(Entry) => {
			match Entry.StdinSender.as_ref() {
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
	let _ = Environment
		.ApplicationState
		.Feature
		.Debug
		.UnregisterDebugSession(&SessionID);

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let TerminateMethod = format!(
		"{}$onDidTerminateDebugSession",
		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	match IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			TerminateMethod,
			json!([{ "id": SessionID.clone() }]),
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

	let _ = Environment.ApplicationHandle.emit(
		"sky://debug/sessionEnd",
		json!({ "sessionId": SessionID.clone() }),
	);

	Ok(())
}
