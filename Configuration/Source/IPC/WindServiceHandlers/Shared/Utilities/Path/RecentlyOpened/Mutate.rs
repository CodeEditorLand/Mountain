//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Mutate: rewrite
//!
//! ## Contract
//!
//! - `Fn<F: FnOnce(&mut Map<String, Value>)>(Apply: F)`: runs one atomic
//!   load-modify-write transaction on `RecentlyOpened.json` through the shared
//!   `Hosted::Persistence::Store` owner (`recently-opened` schema), starting
//!   from an empty map when the file is missing or malformed, ensuring
//!   `workspaces` and `files` arrays exist, calling `Apply`, then writing the
//!   entry map through the owner's schema validation and atomic write.
//! - `MUST` give `Apply` a map that already contains `workspaces` and `files`
//!   (mechanism: `contains_key` + `insert`).
//! - `MUST` serialize load-modify-save cycles with concurrent writers for the
//!   same path: the transaction runs under the store's per-path gate, so no
//!   module-local lock is needed.
//!
//! ## Limits
//!
//! - A malformed file is backed up by the owner, then treated as empty; open
//!   and write failures are logged at warn and the function returns nothing.
//! - Another process writing the same file can still lose an update; the gate
//!   is in-process only.

/// Reads, mutates and writes back `RecentlyOpened.json`.
pub fn Fn<F:FnOnce(&mut serde_json::Map<String, Value>)>(Apply:F) {

	let Target = super::Path::Fn();

	let Store = match Hosted::Persistence::Store::Store::Open(
		&Target,

		Hosted::Persistence::Options::Options::New(super::Path::Schema),
	) {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"workspace",

				"warn: [RecentlyOpened] open failed for {}: {}",

				Target.display(),

				Error
			);

			return;
		},
	};

	if let Err(Error) = Store.Modify(|Entries| {
		let mut Parsed:serde_json::Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		if !Parsed.contains_key("workspaces") {
			Parsed.insert("workspaces".into(), json!([]));
		}

		if !Parsed.contains_key("files") {
			Parsed.insert("files".into(), json!([]));
		}

		Apply(&mut Parsed);

		*Entries = Parsed.into_iter().collect();

		((), true)
	}) {
		dev_log!(
			"workspace",

			"warn: [RecentlyOpened] write failed for {}: {}",

			Target.display(),

			Error
		);
	}
}

use serde_json::{Value, json};

use crate::dev_log;
