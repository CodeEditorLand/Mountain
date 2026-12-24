//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgBool: coercer
//!

/// Returns the boolean at `n`, or `false`.
pub fn Fn(args:&[Value], n:usize) -> bool {
	M!(args |> Key(n) |> Flagged |> Or(false))
}

use serde_json::Value;
