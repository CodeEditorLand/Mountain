//! # IPC::DevLog::DebugOnce: one line per key, per process
//!
//! ## What this is
//!
//! Emits a tagged dev-log line exactly once per process, keyed on `Key`.
//! Subsequent calls with the same key are dropped from the console, while the file
//! sink still records the first occurrence - so a post-mortem shows every probe
//! path that fired.
//!
//! ## What it refuses
//!
//! - A repeated console line: the key set decides, and a key is inserted once.
//! - A lost trace: the file sink is written on the first occurrence regardless of
//!   whether the tag is enabled for the console.
//!
//! Implementation detail: `DebugOnceKeys` is read by `Fn` alone and owns the key
//! set, so it lives here rather than at its own address.

use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::{IsEnabled, WriteToFile};

static DEBUG_ONCE_KEYS:OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn DebugOnceKeys() -> &'static Mutex<HashSet<String>> {
	DEBUG_ONCE_KEYS.get_or_init(|| Mutex::new(HashSet::new()))
}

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
