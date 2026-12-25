//! # LibraryMountain::IPC::WindServiceHandlers::Native::Watcher: watcher channel options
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

pub mod Verbose_Flag;

pub mod Verbose;

pub mod Route;

#[cfg(test)]
mod Test {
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

	use serde_json::json;

	use super::{
		Route::Fn as Route,
		Verbose::Fn as Verbose,
		Verbose_Flag::Const as Verbose_Flag,
	};
}
