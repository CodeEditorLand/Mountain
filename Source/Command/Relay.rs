//! # Command::Relay: the UI-side command bridge, as a composed capability
//!
//! ## What this is
//!
//! A capability, not a mechanism. `CommandRelay` states "this composition can
//! execute a command id on its UI side". `SkyCommandRelay` is the
//! implementation for a composition that carries a Sky workbench.
//!
//! ## Why it exists
//!
//! Some commands are not Mountain's. `workbench.action.closeActiveEditor`
//! closes an editor that Sky owns - Mountain's whole job is to hand the id to
//! the owner. Written inline, that hand-off fused three separate facts into one
//! function: who owns the command, which id it has, and that the transport is
//! `WebviewWindow::emit`. Only ownership holds in every composition; the id and
//! the `sky://` channel are Sky's names and mean nothing where Sky is absent.
//!
//! ## What it refuses
//!
//! A handler that emits into a bridge nobody is listening on and then reports
//! `{ "success": true }`. Where no relay is composed, the relay-dependent
//! command is not registered at all, so the caller sees "command not found" -
//! which is the truth for that composition. Absence stays absence; it never
//! degrades into a no-op that claims success.
//!
//! ## Assembly
//!
//! `Binary::Main::AppLifecycle` passes `Some(SkyCommandRelay)` because
//! Mountain's binary carries Sky. A composition without a workbench passes
//! `None`, and the relay-dependent commands simply do not exist there.
//!
//! ## Boundary
//!
//! The window is resolved per call, not held: Tauri creates the main webview
//! after registration runs, so a relay built during setup has no window to
//! capture yet.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, Wry};

/// A composition's ability to execute a command id on its UI side.
///
/// Implementors own the transport. Callers own the id.
pub trait CommandRelay: Send + Sync {
	/// Hand `Id`, with `Args`, to whichever surface owns it.
	fn Execute(&self, Id:&str, Args:Value) -> Result<(), String>;
}

/// Relay for a composition that carries a Sky workbench.
///
/// Emits `sky://command/execute`, which `Sky/Bridge/InstallCommands.ts` maps
/// onto `ICommandService.executeCommand`.
pub struct SkyCommandRelay {
	ApplicationHandle:AppHandle<Wry>,
}

impl SkyCommandRelay {
	/// Build a relay over the composition's application handle.
	pub fn New(ApplicationHandle:AppHandle<Wry>) -> Self {
		Self { ApplicationHandle }
	}
}

impl CommandRelay for SkyCommandRelay {
	fn Execute(&self, Id:&str, Args:Value) -> Result<(), String> {
		let Window =
			self.ApplicationHandle.get_webview_window("main").ok_or_else(
				|| format!("relay '{}': no main webview to emit on", Id),
			)?;

		Window
			.emit("sky://command/execute", json!({ "id": Id, "args": Args }))
			.map_err(|Error| format!("relay '{}' to Sky failed: {}", Id, Error))
	}
}
