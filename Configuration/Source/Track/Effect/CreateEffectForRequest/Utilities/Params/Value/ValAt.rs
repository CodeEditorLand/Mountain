//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Value::ValAt: positional value

/// Returns a clone of the value at positional index `n`, or `Null` when
/// missing.
pub fn Fn(p: &Value, n: usize) -> Value { M!(p |> Key(n) |> Clone |> Null) }

use serde_json::Value;
