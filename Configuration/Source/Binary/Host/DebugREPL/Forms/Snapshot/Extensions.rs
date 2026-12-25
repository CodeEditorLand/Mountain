//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Extensions: `extensions` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"count":N,"scanned":{<identifier>:
//!   <ExtensionDescriptionStateDTO>},"scan_paths":[path,...],
//!   "registered_commands":[name,...],"proposed_apis":{<identifier>:
//!   [api,...]}}` from `ApplicationState.Extension` (scanned extensions,
//!   registry commands, scan paths, enabled proposed APIs).
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - `count` is the number of scanned extensions in memory; an empty map
//!   before the async extension scan completes is real data, not an error.
//! - `registered_commands` are Mountain's registry command names, not the
//!   renderer's VS Code command palette.

/// Answers the `extensions` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Scanned = State.Extension.ScannedExtensions.GetAll();

	let Count = Scanned.len();

	let mut Sorted:Vec<(String, Value)> = Scanned
		.into_iter()
		.map(|(Identifier, Description)| {
			(
				Identifier,
				serde_json::to_value(&Description).unwrap_or(Value::Null),
			)
		})
		.collect();

	Sorted.sort_by(|A, B| A.0.cmp(&B.0));

	let Extensions:serde_json::Map<String, Value> = Sorted.into_iter().collect();

	let mut Commands:Vec<String> =
		State.Extension.Registry.GetCommands().keys().cloned().collect();

	Commands.sort();

	let Paths:Vec<String> = State
		.Extension
		.Registry
		.GetExtensionScanPaths()
		.iter()
		.map(|Each| Each.display().to_string())
		.collect();

	Reply::Ok(json!({
		"count": Count,
		"scanned": Extensions,
		"scan_paths": Paths,
		"registered_commands": Commands,
		"proposed_apis": State.Extension.Registry.GetEnabledProposedAPIs(),
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
