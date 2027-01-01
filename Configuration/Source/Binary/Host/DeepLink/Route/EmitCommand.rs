//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitCommand: emit a workbench command
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ID>, <Args>) -> Result<(), String>`: emits
//!   `sky://command/execute` with `{ args, id }`.
//!
//! ## Limits
//!
//! - Fire-and-forget; only proves the event was emitted.

/// Emits `sky://command/execute` with `{ id, args }`, the payload
/// `Sky/Bridge/InstallCommands.ts` maps onto `ICommandService.executeCommand`.
pub(super) fn Fn(
	AppHandle:&AppHandle,

	ID:&str,

	Args:Value,
) -> Result<(), String> {

	EmitEvent::Fn(
		AppHandle,

		"sky://command/execute",

		json!({ "args": Args, "id": ID }),
	)
}

use serde_json::{Value, json};

use tauri::AppHandle;

use super::EmitEvent;
