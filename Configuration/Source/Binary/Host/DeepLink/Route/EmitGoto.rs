//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitGoto: emit a goto target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <CLIGotoTargetRow>) -> Result<(), String>`: emits
//!   `sky://command/execute` for `_workbench.open` with the file's URI
//!   components and `[-1, { preserveFocus, selection }]`; the selection is `{
//!   startLineNumber, startColumn }` when the spec named a line and only
//!   `preserveFocus` otherwise (the same options VS Code's goto-line window
//!   request builds).
//!
//! ## Limits
//!
//! - Fire-and-forget; only proves the event was emitted.

/// Emits `_workbench.open` at the target's line/character.
pub(super) fn Fn(
	AppHandle: &AppHandle,

	Target: &crate::CLI::GotoTarget::CLIGotoTargetRow,
) -> Result<(), String> {
	let URI = crate::VSCode::base::common::uri::URI::file::Fn(
		Target.Path.to_string_lossy(),
	);

	let Options = match Target.Line {
		Some(Line) => {
			json!({
				"preserveFocus": false,

				"selection": {
					"startColumn": Target.Character.unwrap_or(1),

					"startLineNumber": Line,
				},
			})
		},

		None => json!({ "preserveFocus": false }),
	};

	EmitCommand::Fn(AppHandle, "_workbench.open", json!([URI, [-1, Options]]))
}

use serde_json::json;
use tauri::AppHandle;

use super::EmitCommand;
