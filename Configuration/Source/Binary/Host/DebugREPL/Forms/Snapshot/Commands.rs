//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Commands: `commands` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"count":N,"commands":[name,...]}` with
//!   the sorted names registered in Mountain's `ExtensionRegistry` command
//!   map (`ApplicationState.Extension.Registry.GetCommands()`).
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - These are Mountain-side registered command names, not the renderer's
//!   VS Code command palette; use `eval` / CDP for workbench commands.

/// Answers the `commands` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let mut Names:Vec<String> =
		State.Extension.Registry.GetCommands().keys().cloned().collect();

	Names.sort();

	Reply::Ok(json!({ "count": Names.len(), "commands": Names }))
}

use serde_json::json;

use super::super::super::Reply;
