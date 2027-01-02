//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Checksum::Route::Fn: dispatches one `checksum:*` command, or `None` for an unknown command

/// Dispatches one `checksum:*` command, or `None` for an unknown command.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value, String>> {
	if Command != "checksum:checksum" {
		return None;
	}

	Some(
		crate::IPC::WindServiceHandlers::Dispatch::Arguments::Text::Fn(
			Arguments, 0, "checksum",
		)
		.map(|Text| Value::String(super::Digest::Fn(&Text))),
	)
}

use serde_json::Value;
