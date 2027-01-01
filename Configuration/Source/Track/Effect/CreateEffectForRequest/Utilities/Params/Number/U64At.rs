//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Number::U64At: positional unsigned integer

/// Returns the unsigned integer at positional index `n`, or `0` when missing
/// or not a number.
pub fn Fn(p: &Value, n: usize) -> u64 { M!(p |> Key(n) |> Numbered |> Or(0)) }

use serde_json::Value;
