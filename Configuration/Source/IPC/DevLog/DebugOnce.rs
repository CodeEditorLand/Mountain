//! # Mountain::IPC::DevLog::DebugOnce: one line per key, per process
//!
//! ## Contract
//!
//! - `Fn(Tag, Key, Line)`: emits `Line` at most once per process for each
//!   distinct `Key`.
//! - `MUST` write the first occurrence to the file sink whether or not the tag
//!   is enabled for the console: enabled tags (or `"all"`) print `[DEV:<TAG>]
//!   <line>` and mirror it, disabled tags write only `[DEV:<TAG>/once] <line>`.
//! - Refuses a repeated console line when `Keys.insert(Key)` returns `false`
//!   (mechanism: early `return`).
//!
//! ## Limits
//!
//! - The key set is never pruned and grows with every distinct key for the
//!   process lifetime.
//! - A poisoned key mutex falls through the `Err` arm and emits the line
//!   without recording the key.
//! Implementation detail: `DebugOnceCache` and `DebugOnceKeys` are read by `Fn`
//! alone and own the key set, so they live here rather than at their own
//! address.

use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::{IsEnabled, WriteToFile};

/// Process-wide set of keys already emitted.
static DebugOnceCache:OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

/// Lazily initialise and borrow the emitted-key set.
fn DebugOnceKeys() -> &'static Mutex<HashSet<String>> {
	DebugOnceCache.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Emit `Line` once for `Key`, tagging the line with `Tag`.
pub fn Fn(Tag:&str, Key:&str, Line:&str) {
	match DebugOnceKeys().lock() {
		Ok(mut Keys) => {
			if !Keys.insert(Key.to_string()) {
				return;
			}
		},

		Err(_) => {},
	}

	if IsEnabled::Fn(Tag) || IsEnabled::Fn("all") {
		let Formatted = format!("[DEV:{}] {}", Tag.to_uppercase(), Line);

		eprintln!("{}", Formatted);

		WriteToFile::Fn(&Formatted);
	} else {
		let Formatted = format!("[DEV:{}/once] {}", Tag.to_uppercase(), Line);

		WriteToFile::Fn(&Formatted);
	}
}
