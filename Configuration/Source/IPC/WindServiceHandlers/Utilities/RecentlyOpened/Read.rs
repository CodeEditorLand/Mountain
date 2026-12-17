//! # Mountain::IPC::WindServiceHandlers::Utilities::RecentlyOpened::Read
//!
//! ## What this is
//!
//! Reads and parses `RecentlyOpened.json` from `super::Path`.
//!
//! ## What it refuses
//!
//! - Missing file or invalid JSON: degrades to the empty envelope
//!   `{ "workspaces": [], "files": [] }`.

use serde_json::{Value, json};

pub fn Fn() -> Result<Value, String> {
	let Path = super::Path::Fn();

	match std::fs::read_to_string(&Path) {
		Ok(Contents) => {
			match serde_json::from_str::<Value>(&Contents) {
				Ok(Parsed) => Ok(Parsed),

				Err(_) => Ok(json!({ "workspaces": [], "files": [] })),
			}
		},

		Err(_) => Ok(json!({ "workspaces": [], "files": [] })),
	}
}
