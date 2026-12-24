//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::ReqStr: coercer
//!

/// Returns the string at `n`, or `msg` as `Err(String)` when missing or not a
/// string.
pub fn Fn<'a>(
	args:&'a [Value],

	n:usize,

	msg:&str,
) -> Result<&'a str, String> {
	M!(args |> Key(n) |> Texted |> Require(msg))
}

use serde_json::Value;
