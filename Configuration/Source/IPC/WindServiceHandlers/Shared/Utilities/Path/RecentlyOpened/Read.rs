//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read: parse
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: reads and parses `RecentlyOpened.json`
//!   from `super::Path` and returns the parsed JSON.
//! - `MUST` degrade to `{ "workspaces": [], "files": [] }` when the file is
//!   missing or invalid (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; it never reports a read or parse error.
//! - Does not check that the parsed JSON is an object or has the envelope keys.

/// Returns the parsed `RecentlyOpened.json`, or the empty envelope.
pub fn Fn() -> Result<Value, String> {

	let Path = super::Path::Fn();

	match std::fs::read_to_string(&Path) {
		Ok(Contents) => {
			match serde_json::from_str::<Value>(&Contents) {
				Ok(Parsed) => Ok(Parsed),

				Err(_) => Ok(json!({ "files": [], "workspaces": [] })),
			}
		},

		Err(_) => Ok(json!({ "files": [], "workspaces": [] })),
	}
}

use serde_json::{Value, json};
