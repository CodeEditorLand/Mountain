//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read: parse
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: loads `RecentlyOpened.json` from
//!   `super::Path` through the shared `Hosted::Persistence::Store` owner
//!   (`recently-opened` schema) and returns the entry map as a JSON object.
//! - `MUST` degrade to `{ "workspaces": [], "files": [] }` when the file is
//!   missing, malformed or not a JSON object record (mechanism: `match` on
//!   `Result`). A legacy bare JSON object map migrates on read; a malformed
//!   payload is backed up by the owner first.
//!
//! ## Limits
//!
//! - Always returns `Ok`; it never reports a read or parse error.
//! - Does not add missing `workspaces`/`files` keys; `Mutate` does.

/// Returns the parsed `RecentlyOpened.json`, or the empty envelope.
pub fn Fn() -> Result<Value, String> {

	let Store = match Hosted::Persistence::Store::Store::Open(
		super::Path::Fn(),

		Hosted::Persistence::Options::Options::New(super::Path::Schema),
	) {
		Ok(Store) => Store,

		Err(_) => return Ok(json!({ "files": [], "workspaces": [] })),
	};

	match Store.Load() {
		Ok(Loaded) => {
			Ok(Value::Object(Loaded.Record.Entries.into_iter().collect()))
		},

		Err(_) => Ok(json!({ "files": [], "workspaces": [] })),
	}
}

use serde_json::{Value, json};
