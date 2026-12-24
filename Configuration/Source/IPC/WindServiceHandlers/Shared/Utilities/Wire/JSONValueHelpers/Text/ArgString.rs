//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::ArgString: coercer
//!

/// Returns an owned copy of the string at `n`, or `""`.
pub fn Fn(args:&[Value], n:usize) -> String {
	M!(args |> Key(n) |> Texted |> Or("") |> Genic)
}

use serde_json::Value;
