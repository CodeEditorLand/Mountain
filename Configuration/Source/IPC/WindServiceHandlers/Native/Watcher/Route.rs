//! # LibraryMountain::IPC::WindServiceHandlers::Native::Watcher::Route::Fn: dispatches one `watcher:*` command, or `None` when unknown

/// Dispatches one `watcher:*` command, or `None` when unknown.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value, String>> {
	match Command {
		"watcher:setVerboseLogging" => {
			let Enabled =
				Arguments.first().and_then(Value::as_bool).unwrap_or(false);

			super::Verbose_Flag::Const.store(Enabled, Ordering::Relaxed);

			dev_log!("watcher", "[Watcher] verbose logging = {}", Enabled);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Watcher:VerboseLogging",
				),
			))
		},

		_ => None,
	}
}

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::dev_log;
