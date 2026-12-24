//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgBoolTrue: coercer
//!

/// Returns the boolean at `n`, or `true` when missing or not a boolean.
pub fn Fn(args:&[Value], n:usize) -> bool {
	M!(args |> Key(n) |> Flagged |> Or(true))
}

use serde_json::Value;
