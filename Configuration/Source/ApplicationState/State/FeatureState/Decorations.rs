//! # LibraryMountain::ApplicationState::State::FeatureState::Decorations: the decoration data per document
//!
//! ## Contract
//!
//! - `DecorationsState`: stores one JSON decoration value per document URI and
//!   tracks registered decoration type keys.
//! - `GetDecoration(<URI>) -> Option<Value>`: returns the stored value or
//!   `None` when the URI has no decoration.
//! - `SetDecoration`/`ClearDecoration`/`GetAll`: store, remove or snapshot the
//!   per-URI decorations.
//! - `RegisterTypeKey(<Key>) -> bool`: returns `true` only when the key was not
//!   already known.
//!
//! ## Limits
//!
//! - Does not validate the decoration JSON shape.
//! - Does not remove a known type key.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

/// A single file/folder decoration: badge letter, tooltip, color hint.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DecorationData {

	/// Single character badge shown in the explorer (e.g. "M" for modified).
	pub Badge:Option<String>,

	/// Tooltip text displayed on hover.
	pub Tooltip:Option<String>,

	/// Color hint for the item label (theme color ID, e.g.
	/// "gitDecoration.modifiedResourceForeground").
	pub Color:Option<String>,

	/// Whether to propagate the badge to parent folders.
	pub Propagate:Option<bool>,
}

/// Stores per-URI file decorations (git badges, error squiggles, custom
/// badges) and a registry of known decoration type keys.
#[derive(Clone)]
pub struct DecorationsState {

	/// Decoration values keyed by document URI.
	Entries:Arc<BBTreeMap<String, Value>>,

	/// Tracks which decoration type keys have been registered so
	/// `setTextEditorDecorations` can auto-register unknown types instead
	/// of silently dropping their decorations.
	KnownTypeKeys:Arc<Mutex<std::collections::HashSet<String>>>,
}

impl Default for DecorationsState {

	fn default() -> Self {
		dev_log!(
			"decorations",

			"[DecorationsState] Initializing default decorations state..."
		);

		Self {
			Entries:Arc::new(BBTreeMap::new()),

			KnownTypeKeys:Arc::new(
				Mutex::new(std::collections::HashSet::new()),
			),
		}
	}
}

impl DecorationsState {

	/// Return the JSON decoration value for a URI, or `None` when not set.
	pub fn GetDecoration(&self, URI:&str) -> Option<Value> {
		self.Entries.read(URI, |_, Decoration| Decoration.clone())
	}

	/// Store or overwrite the decoration for a URI.
	pub fn SetDecoration(&self, URI:&str, Decoration:Value) {
		let _ = self.Entries.insert(URI.to_owned(), Decoration);

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration set for: {}",

			URI
		);
	}

	/// Remove the decoration for a URI.
	pub fn ClearDecoration(&self, URI:&str) {
		self.Entries.remove(URI);

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration cleared for: {}",

			URI
		);
	}

	/// Return all stored decorations as a cloned map.
	pub fn GetAll(&self) -> HashMap<String, Value> {
		self.Entries.range_cloned::<String, _>(..).collect()
	}

	/// Check if a decoration type key is already registered.
	pub fn IsTypeKeyKnown(&self, Key:&str) -> bool {
		self.KnownTypeKeys.lock().contains(Key)
	}

	/// Mark a decoration type key as registered (lazy-register).
	pub fn RegisterTypeKey(&self, Key:&str) -> bool {
		let mut Guard = self.KnownTypeKeys.lock();

		if Guard.contains(Key) {
			false
		} else {
			Guard.insert(Key.to_owned());

			true
		}
	}
}
