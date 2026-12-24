//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Number::ArgU64Or: coercer
//!

/// Returns the unsigned integer at `n`, or `default`.
pub fn Fn(args:&[Value], n:usize, default:u64) -> u64 {
	M!(args |> Key(n) |> Numbered |> Or(default))
}

use serde_json::Value;
