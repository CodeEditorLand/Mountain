//! # LibraryMountain::Track::UIRequest::ResolveUIRequest: UI request result handler
//!
//! ## Contract
//!
//! - `ResolveUIRequest(State<Arc<ApplicationState>>, String, Value) ->
//!   Result<(), String>`: removes the pending request for `RequestID` and sends
//!   `Ok(Result)` on its oneshot.
//! - `MUST` keep the function name `ResolveUIRequest`: it is the Tauri command
//!   wire name and its `__cmd__ResolveUIRequest` companion lives in this
//!   module.
//! - Refuses a dropped receiver by returning `Err(String)` (mechanism:
//!   `Sender::send` error mapped into `Err`).
//! - Accepts an unknown or timed-out id: logs a warning and returns `Ok(())`
//!   (mechanism: `match` on `None`).
//!
//! ## Limits
//!
//! - Does not check whether a request id was already resolved beyond the
//!   `remove` result; a second call logs a warning and succeeds.

/// A specific Tauri command handler for the UI to send back the result of a
/// request-response interaction (like a dialog or message box).
///
/// # Errors
///
/// Returns an error string when the pending request's receiver has been
/// dropped.
#[command]
pub async fn ResolveUIRequest(
	State:State<'_, Arc<ApplicationState>>,

	RequestID:String,

	Result:Value,
) -> Result<(), String> {

	dev_log!("ipc", "[Track/UIRequest] Resolving UI request ID: {}", RequestID);

	#[cfg(not(feature = "ReactorUIState"))]
	let Sender = {
		let mut PendingRequests = State.UI.PendingUserInterfaceRequest.lock();

		PendingRequests.remove(&RequestID)
	};

	#[cfg(feature = "ReactorUIState")]
	let Sender = State.UI.RemovePendingRequest(&RequestID).await;

	match Sender {
		Some(Sender) => {
			if Sender.send(Ok(Result)).is_err() {
				let ErrorMessage = format!(
					"Failed to send result for UI request '{}': receiver was \
					 dropped.",
					RequestID
				);

				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainIPCDispatchFailed,

					"{}",

					ErrorMessage
				);

				return Err(ErrorMessage);
			}
		},

		None => {
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainIPCRequestFallback,

				"[Track/UIRequest] Received a result for an unknown or \
				 timed-out UI request ID: {}",
				RequestID
			);
		},
	}

	Ok(())
}

use std::sync::Arc;

use serde_json::Value;

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
