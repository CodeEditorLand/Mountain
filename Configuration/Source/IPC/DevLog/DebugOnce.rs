//! # LibraryMountain::IPC::DevLog::DebugOnce: one line per key, per process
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

/// Emit `Line` once for `Key`, tagging the line with `Tag`.
pub fn Fn(Tag:&str, Key:&str, Line:&str) {
	match DebugOnceKeys::Fn().lock() {
		Ok(mut Keys) => {
			if !Keys.insert(Key.to_string()) {
				return;
			}
		},

		Err(_) => {},
	}

	if IsEnabled::Fn(Tag) || IsEnabled::Fn("all") {
		let Formatted = format!("[DEV:{}] {}", Tag.to_uppercase(), Line);

		let _ = std::io::Write::write_fmt(
			&mut std::io::stderr(),
			format_args!("{}\n", Formatted),
		);

		WriteToFile::Fn(&Formatted);
	} else {
		WriteToFile::Fn(&format!("[DEV:{}/once] {}", Tag.to_uppercase(), Line));
	}
}

#[path = "DebugOnce/DebugOnceCache.rs"]
pub mod DebugOnceCache;

#[path = "DebugOnce/DebugOnceKeys.rs"]
pub mod DebugOnceKeys;

use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::{IsEnabled, Sink::WriteToFile};
