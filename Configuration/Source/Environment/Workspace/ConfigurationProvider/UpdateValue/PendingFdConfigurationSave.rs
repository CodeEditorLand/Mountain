//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::PendingFdConfigurationSave: pending user-settings snapshots for fd-buffered saves
//!
//! ## Contract
//!
//! - `Record(Fd, PreviousText, TargetArgument)`: remembers the user settings
//!   text captured before `file:open` and the target argument for an open file
//!   descriptor. Fd 0 is ignored.
//! - `Take(Fd) -> Option<(String, Value)>`: removes and returns the pending
//!   entry; called from the `file:close` arm after the fd is closed so
//!   `NotifySavedConfiguration` can diff the previous text against the file
//!   now on disk and notify Sky/Cocoon once.
//! - `Discard(Fd)`: removes an entry without notifying (failed open/close
//!   cleanup).
//!
//! ## Why
//!
//! VS Code saves text models (including the settings editor's user
//! `settings.json`) through the buffered path `file:open` -> `file:write` with
//! a numeric fd -> `file:close`. Mountain routes numeric-fd writes to
//! `FileWriteFd`, which never reaches the whole-file `file:write`/`file:writeFile`
//! arm where `CaptureSavedConfiguration`/`NotifySavedConfiguration` live. The
//! `file:open` arm captures the previous settings text before the descriptor
//! is created (with `create:true` possibly truncating) and records it here;
//! the `file:close` arm takes it and notifies after all chunks were written.
//!
//! ## Limits
//!
//! - Process-global map keyed by fd; an fd that is never closed keeps its
//!   entry (bounded by open descriptors).
//! - Records only paths for which `CaptureSavedConfiguration` returned `Some`
//!   (the user `settings.json`); every other open is ignored.

use std::collections::BTreeMap;

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

type PendingEntry = (String, Value);

static Pending: OnceLock<Mutex<BTreeMap<u64, PendingEntry>>> = OnceLock::new();

fn Table() -> &'static Mutex<BTreeMap<u64, PendingEntry>> {
	Pending.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Records the previous user settings text for an open descriptor.
pub fn Record(Fd: u64, PreviousText: String, TargetArgument: Value) {
	if Fd == 0 {
		return;
	}

	let mut Guard = Table()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.insert(Fd, (PreviousText, TargetArgument));
}

/// Removes and returns the pending save for `Fd`.
pub fn Take(Fd: u64) -> Option<PendingEntry> {
	if Fd == 0 {
		return None;
	}

	let mut Guard = Table()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.remove(&Fd)
}

/// Drops a pending save without notifying (failed open/close cleanup).
pub fn Discard(Fd: u64) {
	if Fd == 0 {
		return;
	}

	let mut Guard = Table()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.remove(&Fd);
}

#[cfg(test)]
mod Test {
	use super::{Discard, Record, Take};

	#[test]
	fn Record_Then_Take_Returns_Previous_Text_And_Target() {
		let Target = serde_json::Value::String("target".to_string());

		Record(9001, "old settings".to_string(), Target.clone());

		let Entry = Take(9001).expect("pending entry");

		assert_eq!(Entry.0, "old settings");

		assert_eq!(Entry.1, Target);

		assert!(Take(9001).is_none());
	}

	#[test]
	fn Take_Missing_Or_Zero_Fd_Is_None() {
		assert!(Take(0).is_none());

		assert!(Take(999_999).is_none());
	}

	#[test]
	fn Discard_Drops_Without_Returning() {
		Record(9002, "old".to_string(), serde_json::Value::Null);

		Discard(9002);

		assert!(Take(9002).is_none());
	}

	#[test]
	fn Record_Overwrites_Same_Fd() {
		Record(9003, "first".to_string(), serde_json::Value::Null);

		Record(9003, "second".to_string(), serde_json::Value::Null);

		assert_eq!(Take(9003).expect("entry").0, "second");
	}

	#[test]
	fn Record_Ignores_Zero_Fd() {
		Record(0, "zero".to_string(), serde_json::Value::Null);

		assert!(Take(0).is_none());
	}
}
