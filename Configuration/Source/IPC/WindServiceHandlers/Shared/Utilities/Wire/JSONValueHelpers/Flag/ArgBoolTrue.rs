//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgBoolTrue: coercer
//!

use serde_json::Value;

/// Returns the boolean at `n`, or `true` when missing or not a boolean.
pub fn Fn(args:&[Value], n:usize) -> bool {
	M!(args |> Key(n) |> Flagged |> Or(true))
}
