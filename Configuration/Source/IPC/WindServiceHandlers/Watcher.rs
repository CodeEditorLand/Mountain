//! # LibraryMountain::IPC::WindServiceHandlers::Watcher: watcher channel options
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `watcher:setVerboseLogging` with a boolean argument by storing the
//!   process-wide verbose flag (`Verbose_Flag`) and acking
//!   `Watcher:VerboseLogging`; unknown `watcher:*` commands return `None`.
//! - `Verbose() -> bool`: reads the flag; `FileWatcherProvider` gates its
//!   per-event verbose logs on it.
//! - `MUST` default to `false` (verbose logging off until requested).
//!
//! ## Limits
//!
//! - The flag only gates Mountain's watcher verbose logs; it does not change
//!   `log` filter levels or OS watcher verbosity.
//! - `watcher:watch` / `watcher:unwatch` are not handled here: file watching
//!   runs through `file:watch` / `file:unwatch`.

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::dev_log;

/// Process-wide verbose watcher logging flag.
static Verbose_Flag:AtomicBool = AtomicBool::new(false);

/// Reads the verbose watcher logging flag.
pub fn Verbose() -> bool { Verbose_Flag.load(Ordering::Relaxed) }

/// Dispatches one `watcher:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"watcher:setVerboseLogging" => {
			let Enabled =
				Arguments.first().and_then(Value::as_bool).unwrap_or(false);

			Verbose_Flag.store(Enabled, Ordering::Relaxed);

			dev_log!("watcher", "[Watcher] verbose logging = {}", Enabled);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Watcher:VerboseLogging",
			)))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn Set_Verbose_Logging_Toggles_Flag() {
		Route("watcher:setVerboseLogging", &[json!(true)])
			.expect("verbose arm")
			.expect("verbose ok");

		assert!(Verbose());

		Route("watcher:setVerboseLogging", &[json!(false)])
			.expect("verbose arm")
			.expect("verbose ok");

		assert!(!Verbose());

		assert!(Route("watcher:unknown", &[]).is_none());
	}
}
