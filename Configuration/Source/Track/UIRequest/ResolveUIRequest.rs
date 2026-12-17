//! # Mountain::Track::UIRequest::ResolveUIRequest
//!
//! ## What this is
//!
//! Tauri command `ResolveUIRequest`: looks up a pending UI request by id,
//! removes it from `PendingUserInterfaceRequest` and completes its oneshot with
//! the result.
//!
//! ## What it refuses
//!
//! - A dropped receiver: `"Failed to send result for UI request '…': receiver
//!   was dropped."`; unknown or timed-out ids are logged as warnings and
//!   accepted.

use std::sync::Arc;

use serde_json::Value;
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

/// A specific Tauri command handler for the UI to send back the result of a
/// request-response interaction (like a dialog or message box).
#[command]
pub async fn ResolveUIRequest(
	State:State<'_, Arc<ApplicationState>>,

	RequestID:String,

	Result:Value,
) -> Result<(), String> {
	dev_log!("ipc", "[Track/UIRequest] Resolving UI request ID: {}", RequestID);

	let Sender = {
		let mut PendingRequests = State.UI.PendingUserInterfaceRequest.lock();

		PendingRequests.remove(&RequestID)
	};

	match Sender {
		Some(Sender) => {
			if Sender.send(Ok(Result)).is_err() {
				let ErrorMessage = format!(
					"Failed to send result for UI request '{}': receiver was \
					 dropped.",
					RequestID
				);

				dev_log!("ipc", "error: {}", ErrorMessage);

				return Err(ErrorMessage);
			}
		},

		None => {
			dev_log!(
				"ipc",
				"warn: [Track/UIRequest] Received a result for an unknown or \
				 timed-out UI request ID: {}",
				RequestID
			);
		},
	}

	Ok(())
}
