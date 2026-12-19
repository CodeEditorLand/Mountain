//! # Mountain::Command::Relay: the UI-side command bridge capability
//!
//! ## Contract
//!
//! - `CommandRelay` declares `Execute(&self, Id, Args) -> Result<(), String>`:
//!   hands a command id and JSON arguments to whichever surface owns it;
//!   implementors own the transport and callers own the id.
//! - `SkyCommandRelay::New(ApplicationHandle) -> SkyCommandRelay`: builds the
//!   relay over the composition's application handle.
//! - `SkyCommandRelay` implements `CommandRelay`: resolves the `main` webview
//!   window per call and emits `sky://command/execute` with `{ args, id }`.
//! - `MUST NOT` report success when no relay is composed: `Bootstrap` omits
//!   relay-dependent routes when `Relay` is `None`, so absence stays absence.
//! - Refuses a missing `main` webview and an emit failure (mechanism: `Result`
//!   from `ok_or_else` and `Emitter::emit`).
//!
//! ## Limits
//!
//! - Does not hold or cache the main window: it is resolved from the handle on
//!   each `Execute`.
//! - Does not guarantee the renderer has installed the `sky://command/execute`
//!   listener.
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

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, Wry};

/// A composition's ability to execute a command id on its UI side.
///
/// Implementors own the transport. Callers own the id.
pub trait CommandRelay: Send + Sync {
	/// Hands `Id`, with `Args`, to whichever surface owns it.
	///
	/// # Errors
	///
	/// Returns an error string when the surface cannot accept the command.
	fn Execute(&self, Id:&str, Args:Value) -> Result<(), String>;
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
	pub fn New(ApplicationHandle:AppHandle<Wry>) -> Self {
		Self { ApplicationHandle }
	}
}

impl CommandRelay for SkyCommandRelay {
	/// Emits `sky://command/execute` on the `main` webview.
	///
	/// # Errors
	///
	/// Returns an error string when no `main` webview exists or the emit
	/// fails.
	fn Execute(&self, Id:&str, Args:Value) -> Result<(), String> {
		let Window =
			self.ApplicationHandle.get_webview_window("main").ok_or_else(
				|| format!("relay '{}': no main webview to emit on", Id),
			)?;

		Window
			.emit("sky://command/execute", json!({ "args": Args, "id": Id }))
			.map_err(|Error| format!("relay '{}' to Sky failed: {}", Id, Error))
	}
}
