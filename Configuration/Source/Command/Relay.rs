//! # LibraryMountain::Command::Relay: the UI-side command bridge capability
//!
//! ## Contract
//!
//! - `CommandRelay` declares `Execute(&self, ID, Args) -> Result<(), String>`
//!   (fire-and-forget) and `ExecuteAwait(&self, ID, Args) -> Result<Value,
//!   String>` (request/reply): both hand a command id and JSON arguments to
//!   whichever surface owns it; implementors own the transport and callers own
//!   the id.
//! - `SkyCommandRelay::New(ApplicationHandle) -> SkyCommandRelay`: builds the
//!   relay over the composition's application handle.
//! - `SkyCommandRelay` implements `CommandRelay`: resolves the `main` webview
//!   window per call and emits `sky://command/execute` with `{ args, id }` for
//!   `Execute`, or `{ RequestIdentifier, Payload: { args, id } }` for
//!   `ExecuteAwait` through `UserInterfaceProvider::SendUserInterfaceRequest`,
//!   which awaits the matching `ResolveUIRequest` reply (300 s timeout).
//! - `MUST NOT` report success when no relay is composed: `Bootstrap` omits
//!   relay-dependent routes when `Relay` is `None`, so absence stays absence.
//! - Refuses a missing `main` webview and an emit failure (mechanism: `Result`
//!   from `ok_or_else` and `Emitter::emit`); `ExecuteAwait` also refuses an
//!   unavailable application state, a closed response channel and a timeout.
//!
//! ## Limits
//!
//! - Does not hold or cache the main window: it is resolved from the handle on
//!   each call.
//! - Does not guarantee the renderer has installed the `sky://command/execute`
//!   listener; an awaited call that never receives a reply times out after
//!   300 s and removes its pending entry.
//! - Does not implement any command itself; it only emits to Sky.
//! - Composition is outside this module: `Binary::Main::AppLifecycle` passes
//!   `Some(SkyCommandRelay)` under `Capability/CommandRelay`, and a composition
//!   without a workbench passes `None`.
//!
//! Cohesive mechanism: `CommandRelay` and its `SkyCommandRelay` implementation
//! are one capability and transport pair.
//!
//! Because: the main webview is created after command registration, so a
//! relay built during setup has no window to capture yet.

use std::sync::Arc;

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::ApplicationState::State::ApplicationState::ApplicationState;

/// A composition's ability to execute a command id on its UI side.
///
/// Implementors own the transport. Callers own the id.
#[async_trait]
pub trait CommandRelay: Send + Sync {

	/// Hands `ID`, with `Args`, to whichever surface owns it.
	///
	/// # Errors
	///
	/// Returns an error string when the surface cannot accept the command.
	fn Execute(&self, ID:&str, Args:Value) -> Result<(), String>;

	/// Hands `ID`, with `Args`, to whichever surface owns it and awaits the
	/// command's result through the shared pending-UI-request channel.
	///
	/// # Errors
	///
	/// Returns an error string when the surface cannot accept the command,
	/// the application state is unavailable, the response channel closes or
	/// the reply times out.
	async fn ExecuteAwait(&self, ID:&str, Args:Value) -> Result<Value, String>;
}

/// Relay for a composition that carries a Sky workbench.
///
/// Emits `sky://command/execute`, which
/// `Element/Sky/Source/Function/Sky/Bridge/InstallCommands.ts` maps onto
/// `ICommandService.executeCommand`.
pub struct SkyCommandRelay {

	/// The application handle used to resolve the `main` webview per call.
	ApplicationHandle:AppHandle<Wry>,
}

impl SkyCommandRelay {

	/// Builds a relay over the composition's application handle.
	///
	/// `ExecuteAwait` additionally reads the managed `Arc<ApplicationState>`
	/// from that handle to reach the shared pending-UI-request map.
	pub fn New(ApplicationHandle:AppHandle<Wry>) -> Self {
		Self { ApplicationHandle }
	}
}

#[async_trait]
impl CommandRelay for SkyCommandRelay {

	/// Emits `sky://command/execute` on the `main` webview.
	///
	/// # Errors
	///
	/// Returns an error string when no `main` webview exists or the emit
	/// fails.
	fn Execute(&self, ID:&str, Args:Value) -> Result<(), String> {
		self.ApplicationHandle
			.get_webview_window("main")
			.ok_or_else(|| {
				format!("relay '{}': no main webview to emit on", ID)
			})?
			.emit("sky://command/execute", json!({ "args": Args, "id": ID }))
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
	async fn ExecuteAwait(&self, ID:&str, Args:Value) -> Result<Value, String> {
		let ApplicationState = self
			.ApplicationHandle
			.try_state::<Arc<ApplicationState>>()
			.ok_or_else(|| {
				format!("relay '{}': application state unavailable", ID)
			})?
			.inner()
			.clone();

		if self.ApplicationHandle.get_webview_window("main").is_none() {
			return Err(format!(
				"relay '{}': no main webview to emit on",

				ID
			));
		}

		// Reuse the shared UI request/reply channel: the relay only holds the
		// application handle, so build a lightweight environment around the
		// managed state to reach the helper that owns the pending-request map.
		let Environment =
			crate::Environment::MountainEnvironment::MountainEnvironment::Create(
				self.ApplicationHandle.clone(),

				ApplicationState,
			);

		crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
			&Environment,

			"sky://command/execute",

			json!({ "args": Args, "id": ID }),
		)
		.await
		.map_err(|Error| format!("relay '{}' to Sky failed: {}", ID, Error))
	}
}
