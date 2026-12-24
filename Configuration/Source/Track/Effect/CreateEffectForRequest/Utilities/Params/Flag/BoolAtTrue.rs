//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Flag::BoolAtTrue: positional boolean defaulting true

use serde_json::Value;

/// Returns the boolean at positional index `n`, or `true` when missing or not
/// a boolean.
pub fn Fn(p:&Value, n:usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(true))
}
