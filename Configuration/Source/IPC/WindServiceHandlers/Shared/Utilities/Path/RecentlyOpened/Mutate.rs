//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Mutate: rewrite
//!
//! ## Contract
//!
//! - `Fn<F: FnOnce(&mut Map<String, Value>)>(Apply: F)`: reads
//!   `RecentlyOpened.json`, starts from an empty map when it is missing or not
//!   a JSON object, ensures `workspaces` and `files` arrays exist, calls
//!   `Apply`, then creates the parent directory and writes pretty-printed JSON.
//! - `MUST` give `Apply` a map that already contains `workspaces` and `files`
//!   (mechanism: `contains_key` + `insert`).
//!
//! ## Limits
//!
//! - Ignores read and parse failures; create-directory, serialise and write
//!   failures are logged at warn and the function returns nothing.
//! - A concurrent writer can be overwritten; there is no locking.

/// Reads, mutates and writes back `RecentlyOpened.json`.
pub fn Fn<F:FnOnce(&mut serde_json::Map<String, Value>)>(Apply:F) {
	let Path = super::Path::Fn();

	let mut Parsed:serde_json::Map<String, Value> = M!(std::fs::read_to_string(&Path)
		.ok()
		.and_then(|Contents| serde_json::from_str::<Value>(&Contents).ok())
		.and_then(|V| V.as_object().cloned())
		|> Default);

	if !Parsed.contains_key("workspaces") {
		Parsed.insert("workspaces".into(), json!([]));
	}

	if !Parsed.contains_key("files") {
		Parsed.insert("files".into(), json!([]));
	}

	Apply(&mut Parsed);

	match Path.parent() {
		Some(Parent) => {
			if let Err(Error) = std::fs::create_dir_all(Parent) {
				dev_log!(
					"workspace",
					"warn: [RecentlyOpened] create_dir_all failed for {}: {}",
					Parent.display(),
					Error
				);
			}
		},

		None => {},
	}

	match serde_json::to_vec_pretty(&Value::Object(Parsed)) {
		Ok(Serialised) => {
			if let Err(Error) = std::fs::write(&Path, Serialised) {
				dev_log!(
					"workspace",
					"warn: [RecentlyOpened] write failed for {}: {}",
					Path.display(),
					Error
				);
			}
		},

		Err(Error) => {
			dev_log!(
				"workspace",
				"warn: [RecentlyOpened] serialize failed: {}",
				Error
			);
		},
	}
}

use serde_json::{Value, json};

use crate::dev_log;
