//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::ArrayUnwrap: one-level array unwrap

/// Unwraps one level of outer array (`[payload]` becomes `payload`); returns
/// the input unchanged otherwise.
///
/// Handles callers that always wrap in an array versus those that send the
/// value directly.
pub fn Fn(p: &Value) -> Value {
	if p.is_array() { M!(p |> Key(0) |> Clone |> Null) } else { p.clone() }
}

use serde_json::Value;
