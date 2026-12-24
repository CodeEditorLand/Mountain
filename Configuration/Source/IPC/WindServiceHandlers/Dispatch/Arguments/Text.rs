//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Arguments::Text::Fn: Text
//!

/// Reads a required string argument or returns an error naming the method.
pub fn Fn(
	Arguments:&[Value],

	Index:usize,

	Method:&str,
) -> Result<String, String> {
	Arguments.get(Index).and_then(Value::as_str).map(str::to_string).ok_or_else(
		|| format!("{}: argument {} must be a string", Method, Index),
	)
}

use serde_json::Value;
