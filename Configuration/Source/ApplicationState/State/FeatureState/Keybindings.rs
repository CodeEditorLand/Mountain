//! # Mountain::ApplicationState::State::FeatureState::Keybindings: the registered keybindings
//!
//! ## Contract
//!
//! - `KeybindingState`: holds dynamic keybinding entries in insertion order.
//! - `AddKeybinding(<CommandID>, <Keybinding>, <When>)`: removes every entry
//!   for `<CommandID>` and appends one with `Source: None`.
//! - `AddKeybindingFromSource(<CommandID>, <Keybinding>, <When>, <Source>)`:
//!   replaces only the entry with the same command and source.
//! - `RemoveKeybindingsBySource(<Source>) -> usize`: removes every entry from
//!   `<Source>` and returns the count removed.
//! - `RemoveKeybinding`/`LookupKeybinding`/`GetAllKeybindings`: remove by
//!   command, return the first matching binding, or clone all entries.
//! - Every mutation bumps `Revision`; `GetResolvedCache`/`SetResolvedCache`
//!   hold the resolved rule list keyed by that revision and the user
//!   `keybindings.json` file stamp, so callers never rebuild an unchanged list.
//!
//! ## Limits
//!
//! - Does not validate key expressions or when-clauses.
//! - `LookupKeybinding` returns the first matching entry when several sources
//!   bind the same command.
//! - The cache stores the serialized JSON `Value`; a hit still clones it to
//!   return an owned value to the caller.

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

use crate::dev_log;

/// Identifies the state a cached resolved keybinding list was built from:
/// the dynamic-entry revision plus the user `keybindings.json` file stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedKeybindingStamp {

	/// Dynamic-entry revision when the list was resolved.
	pub Revision:u64,

	/// Modification time of the user `keybindings.json`, or `None` when the
	/// file is absent or its metadata could not be read.
	pub Modified:Option<std::time::SystemTime>,

	/// Length in bytes of the user `keybindings.json`, `0` when absent.
	pub Length:u64,
}

/// Cached resolved rule list paired with the stamp it was built from.
#[derive(Clone)]
struct ResolvedKeybindingCache {

	Stamp:ResolvedKeybindingStamp,

	Rules:serde_json::Value,
}

/// A single registered dynamic keybinding entry.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeybindingEntry {

	/// Command identifier (e.g. "workbench.action.files.save").
	#[serde(rename = "CommandId")]
	pub CommandID:String,

	/// Key expression (e.g. "ctrl+s", "cmd+shift+p").
	pub Keybinding:String,

	/// Optional when-clause (e.g. "editorFocus && !editorReadonly").
	pub When:Option<String>,

	/// Origin of the entry: extension identifier for
	/// `RegisterExtensionKeybindings`, `None` for `keybinding:add` entries
	/// registered without an owner.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source:Option<String>,
}

/// Stores dynamically registered keyboard shortcuts.
#[derive(Clone)]
pub struct KeybindingState {

	/// Registered keybinding entries in insertion order.
	Entries:Arc<Mutex<Vec<KeybindingEntry>>>,

	/// Monotonic counter bumped on every entry mutation; cached resolved
	/// lists keyed on an older revision are ignored.
	Revision:Arc<AtomicU64>,

	/// Most recent resolved keybinding list, reused while the revision and
	/// user file stamp still match.
	ResolvedCache:Arc<Mutex<Option<ResolvedKeybindingCache>>>,
}

impl Default for KeybindingState {

	fn default() -> Self {
		dev_log!(
			"keybinding",

			"[KeybindingState] Initializing default keybinding state..."
		);

		Self {
			Entries:Arc::new(Mutex::new(Vec::new())),

			Revision:Arc::new(AtomicU64::new(0)),

			ResolvedCache:Arc::new(Mutex::new(None)),
		}
	}
}

impl KeybindingState {

	/// Register a dynamic keybinding (replaces any existing entry for the same
	/// command).
	pub fn AddKeybinding(
		&self,

		CommandID:String,

		Keybinding:String,

		When:Option<String>,
	) {
		let mut Guard = self.Entries.lock();

		Guard.retain(|E| E.CommandID != CommandID);

		Guard.push(KeybindingEntry {
			CommandID:CommandID.clone(),
			Keybinding,
			Source:None,
			When,
		});

		self.Revision.fetch_add(1, Ordering::Release);

		dev_log!(
			"keybinding",

			"[KeybindingState] Keybinding added for: {}",

			CommandID
		);
	}

	/// Register a dynamic keybinding owned by a source (extension
	/// identifier). Unlike `AddKeybinding` this does NOT displace entries
	/// for the same command from other sources - an extension contributing
	/// a binding must not silently erase a user-registered one. It replaces
	/// only its own previous entry for the same command.
	pub fn AddKeybindingFromSource(
		&self,

		CommandID:String,

		Keybinding:String,

		When:Option<String>,

		Source:String,
	) {
		let mut Guard = self.Entries.lock();

		Guard.retain(|E| {
			!(E.CommandID == CommandID
				&& E.Source.as_deref() == Some(Source.as_str()))
		});

		Guard.push(KeybindingEntry {
			CommandID:CommandID.clone(),
			Keybinding,
			Source:Some(Source.clone()),
			When,
		});

		self.Revision.fetch_add(1, Ordering::Release);

		dev_log!(
			"keybinding",

			"[KeybindingState] Keybinding added for: {} (source: {})",

			CommandID,

			Source
		);
	}

	/// Remove every dynamic keybinding registered by a source. Returns the
	/// number of entries removed so callers can report it.
	pub fn RemoveKeybindingsBySource(&self, Source:&str) -> usize {
		let mut Guard = self.Entries.lock();

		let Before = Guard.len();

		Guard.retain(|E| E.Source.as_deref() != Some(Source));

		let Removed = Before - Guard.len();

		if Removed > 0 {
			self.Revision.fetch_add(1, Ordering::Release);
		}

		dev_log!(
			"keybinding",

			"[KeybindingState] {} keybinding(s) removed for source: {}",

			Removed,

			Source
		);

		Removed
	}

	/// Remove all dynamic keybindings for a command.
	pub fn RemoveKeybinding(&self, CommandID:&str) {
		let mut Guard = self.Entries.lock();

		let Before = Guard.len();

		Guard.retain(|E| E.CommandID != CommandID);

		if Guard.len() != Before {
			self.Revision.fetch_add(1, Ordering::Release);
		}

		dev_log!(
			"keybinding",

			"[KeybindingState] Keybinding removed for: {}",

			CommandID
		);
	}

	/// Return the resolved keybinding string for a command, or `None`.
	pub fn LookupKeybinding(&self, CommandID:&str) -> Option<String> {
		self.Entries
			.lock()
			.iter()
			.find(|E| E.CommandID == CommandID)
			.map(|E| E.Keybinding.clone())
	}

	/// Return all registered dynamic keybinding entries.
	pub fn GetAllKeybindings(&self) -> Vec<KeybindingEntry> {
		self.Entries.lock().clone()
	}

	/// Current revision of the dynamic keybinding entries; cache stamps
	/// carry it so a mutation invalidates any previously resolved list.
	pub fn GetRevision(&self) -> u64 { self.Revision.load(Ordering::Acquire) }

	/// Return the cached resolved rule list when its stamp still matches.
	pub fn GetResolvedCache(
		&self,

		Stamp:&ResolvedKeybindingStamp,
	) -> Option<serde_json::Value> {
		let Guard = self.ResolvedCache.lock();

		match Guard.as_ref() {
			Some(Cache) if Cache.Stamp == *Stamp => Some(Cache.Rules.clone()),

			_ => None,
		}
	}

	/// Cache a resolved rule list under the stamp it was built from.
	pub fn SetResolvedCache(
		&self,

		Stamp:ResolvedKeybindingStamp,

		Rules:serde_json::Value,
	) {
		*self.ResolvedCache.lock() =
			Some(ResolvedKeybindingCache { Stamp, Rules });
	}
}
