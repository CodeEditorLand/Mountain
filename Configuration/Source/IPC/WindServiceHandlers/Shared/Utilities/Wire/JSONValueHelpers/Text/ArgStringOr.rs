//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::ArgStringOr: coercer
//!

/// Returns the string at `n`, or `default` when missing or not a string.
pub fn Fn(args:&[Value], n:usize, default:&str) -> String {
	M!(args |> Key(n) |> Texted |> Or(default) |> Genic)
}

use serde_json::Value;
