//! # LibraryMountain::Command::Relay::SkyCommandRelay::ImplCommandRelay: relay trait implementation
//!
//! ## Contract
//!
//! - `impl CommandRelay::RelayCommandRelay for Struct`: resolves the `main`
//!   webview window per call and emits `sky://command/execute` with `{ args, id
//!   }` for `Execute`, or `{ RequestIdentifier, Payload: { args, id } }` for
//!   `ExecuteAwait` through
//!   `UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn`, which
//!   awaits the matching `ResolveUIRequest` reply (300 s timeout).
//! - Refuses a missing `main` webview and an emit failure (mechanism: `Result`
//!   from `ok_or_else` and `Emitter::emit`); `ExecuteAwait` also refuses an
//!   unavailable application state, a closed response channel and a timeout.
//!
//! ## Limits
//!
//! - Does not hold or cache the main window: it is resolved from the handle on
//!   each call.
//! - Does not guarantee the renderer has installed the `sky://command/execute`
//!   listener; an awaited call that never receives a reply times out after 300
//!   s and removes its pending entry.

#[async_trait]
impl CommandRelay for RelaySkyCommandRelay {
	/// Emits `sky://command/execute` on the `main` webview.
	///
	/// # Errors
	///
	/// Returns an error string when no `main` webview exists or the emit
	/// fails.
	fn Execute(&self, ID: &str, Args: Value) -> Result<(), String> {
		self.ApplicationHandle
			.get_webview_window("main")
			.ok_or_else(|| {
				format!("relay '{}': no main webview to emit on", ID)
			})?
			.emit(
				"sky://command/execute",
				json!({
					"Origin": Common::IPC::Origin::Origin::Mountain.AsStr(),
					"args": Args,
					"id": ID
				}),
			)
			.map_err(|Error| format!("relay '{}' to Sky failed: {}", ID, Error))
	}

	/// Emits `sky://command/execute` with a request identifier and awaits the
	/// matching `ResolveUIRequest` reply.
	///
	/// # Errors
	///
	/// Returns an error string when the application state is unavailable, no
	/// `main` webview exists, the emit fails, the response channel closes or
	/// the 300 s timeout elapses.
	async fn ExecuteAwait(
		&self,

		ID: &str,

		Args: Value,
	) -> Result<Value, String> {
		let ApplicationState = self
			.ApplicationHandle
			.try_state::<Arc<ApplicationState>>()
			.ok_or_else(|| {
				format!("relay '{}': application state unavailable", ID)
			})?
			.inner()
			.clone();

		if self.ApplicationHandle.get_webview_window("main").is_none() {
			return Err(format!("relay '{}': no main webview to emit on", ID));
		}

		// Reuse the shared UI request/reply channel: the relay only holds the
		// application handle, so build a lightweight environment around the
		// managed state to reach the helper that owns the pending-request map.
		let Environment =
			crate::Environment::MountainEnvironment::MountainEnvironment::Create(
				self.ApplicationHandle.clone(),

				ApplicationState,
			);

		crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::SendWithOrigin(
			&Environment,

			"sky://command/execute",

			json!({ "args": Args, "id": ID }),

			Common::IPC::Origin::Origin::Mountain,
		)
		.await
		.map_err(|Error| format!("relay '{}' to Sky failed: {}", ID, Error))
	}
}

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::RelaySkyCommandRelay;
use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay,
};
