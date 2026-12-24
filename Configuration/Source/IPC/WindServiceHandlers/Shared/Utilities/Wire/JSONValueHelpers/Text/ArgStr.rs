//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::ArgStr: coercer
//!

use serde_json::Value;

/// Returns the string at `n`, or `""` when missing or not a string.
pub fn Fn(args:&[Value], n:usize) -> &str {
	M!(args |> Key(n) |> Texted |> Or(""))
}
