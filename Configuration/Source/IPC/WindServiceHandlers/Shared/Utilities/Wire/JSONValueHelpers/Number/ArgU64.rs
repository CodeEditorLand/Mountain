//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Number::ArgU64: coercer
//!

use serde_json::Value;

/// Returns the unsigned integer at `n`, or `0`.
pub fn Fn(args:&[Value], n:usize) -> u64 {
	M!(args |> Key(n) |> Numbered |> Or(0))
}
