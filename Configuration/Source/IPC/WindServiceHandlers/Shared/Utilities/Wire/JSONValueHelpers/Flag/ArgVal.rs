//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgVal: coercer
//!

use serde_json::Value;

/// Returns a clone of the value at `n`, or `Value::Null`.
pub fn Fn(args:&[Value], n:usize) -> Value {
	M!(args |> Key(n) |> Clone |> Null)
}
