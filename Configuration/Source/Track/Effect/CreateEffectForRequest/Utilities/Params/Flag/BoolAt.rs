//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Flag::BoolAt: positional boolean

/// Returns the boolean at positional index `n`, or `false` when missing or
/// not a boolean.
pub fn Fn(p: &Value, n: usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(false))
}

use serde_json::Value;
