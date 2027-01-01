//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Number::U64AtOr: positional unsigned integer with default

/// Returns the unsigned integer at positional index `n`, or `default` when
/// missing or not a number.
pub fn Fn(p: &Value, n: usize, default: u64) -> u64 {
	M!(p |> Key(n) |> Numbered |> Or(default))
}

use serde_json::Value;
