//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Value::ObjVal: object field value

/// Returns a clone of the field `key`, or `Null` when missing.
pub fn Fn(p: &Value, key: &str) -> Value { M!(p |> Key(key) |> Clone |> Null) }

use serde_json::Value;
