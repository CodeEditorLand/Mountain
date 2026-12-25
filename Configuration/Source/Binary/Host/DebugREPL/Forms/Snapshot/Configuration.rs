//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Configuration: `config` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"global":<json>,"workspace":<json>,
//!   "memory":<json>}` with the merged global configuration, merged
//!   workspace configuration and the process-local in-memory override layer
//!   from `ApplicationState.Configuration`.
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - Read-only clones; the reply can be large on a full workbench, bounded
//!   only by the 1 MiB request-line cap on input (replies have no cap).

/// Answers the `config` / `configuration` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Configuration = &State.Configuration;

	Reply::Ok(json!({
		"global": Configuration.GetGlobalConfiguration(),
		"workspace": Configuration.GetWorkSpaceConfiguration(),
		"memory": Configuration.GetMemoryConfiguration(),
	}))
}

use serde_json::json;

use super::super::super::Reply;
