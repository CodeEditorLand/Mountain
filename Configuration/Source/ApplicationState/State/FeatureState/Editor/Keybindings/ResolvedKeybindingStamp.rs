//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp: resolved keybinding cache stamp row
//!
//! ## Contract
//!
//! - `Struct = Container<ResolvedKeybindingStampKind>` (`Row<...>`): one
//!   canonical cache stamp row whose `Body` (`StampFields`) carries the
//!   dynamic-entry `Revision`, the user `keybindings.json` `Modified` time
//!   (absent when the file is missing or unreadable) and its `Length` in bytes
//!   (`0` when absent).
//! - `New(Revision, Modified, Length)` builds one stamp row with canonical
//!   identity `ResolvedKeybindingStamp:<Revision>:<Length>`; equality of two
//!   stamps compares identity and body, so a stamp matches only when revision,
//!   modified time and length all match.

/// Typed body of one resolved-keybinding cache stamp row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampFields {
	/// Dynamic-entry revision when the list was resolved.
	pub Revision: u64,

	/// Modification time of the user `keybindings.json`, or `None` when the
	/// file is absent or its metadata could not be read.
	pub Modified: Option<std::time::SystemTime>,

	/// Length in bytes of the user `keybindings.json`, `0` when absent.
	pub Length: u64,
}

/// Canonical Container subject kind for one resolved-keybinding cache stamp
/// row.
Common::Define_Notice_Kind!(
	ResolvedKeybindingStampKind,
	"ResolvedKeybindingStamp",
	StampFields
);

/// Identifies the state a cached resolved keybinding list was built from:
/// canonical `Container<ResolvedKeybindingStampKind>` row.
pub type KeybindingsResolvedKeybindingStamp =
	Common::Notice::Row<ResolvedKeybindingStampKind>;

/// Builds one resolved-keybinding cache stamp row.
pub fn New(
	Revision: u64,

	Modified: Option<std::time::SystemTime>,

	Length: u64,
) -> KeybindingsResolvedKeybindingStamp {
	KeybindingsResolvedKeybindingStamp::From_Body(
		format!("ResolvedKeybindingStamp:{Revision}:{Length}"),
		StampFields { Revision, Modified, Length },
	)
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::dev_log;
